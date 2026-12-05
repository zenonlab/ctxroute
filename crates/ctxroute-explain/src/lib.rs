//! Port of `tools/explain.js`: "for THIS action, what injects, and WHY (or why NOT)?".
//! WARNING: read-only, ZERO state writes (a `once` doc consumed by a diagnostic would deprive the
//! real session), fail-LOUD (exit 2 + TOOL FAILURE: a diagnostic mute about its own failure
//! reads as "nothing injects"), and it consumes the SAME functions as the gate: `collect_all`
//! then `decide`. Never a second collection, never a second matching logic.

#![forbid(unsafe_code)]

pub mod args;
pub mod cli;
pub mod diagnose;
pub mod render;
pub use cli::cli;

use ctxroute_adapters::{Collect, collect_all, load_config};
use ctxroute_corpus::Corpus;
use ctxroute_gate::{Decision, Gesture, Meter, decide};
use ctxroute_jsops::to_js_string;
use ctxroute_jsvalue::{JsObject, JsStr, JsValue, object};
use ctxroute_journal::Writer;
use ctxroute_paths::runtime::{Host, file_docs_dir};

/// `JSON.stringify(v)` as a template renders it: the one owner, `ctxroute_jsvalue::quote`.
pub use ctxroute_jsvalue::quote as json;

/// `${v}`.
pub fn text(v: &JsValue) -> String {
    to_js_string(v).to_utf8_lossy()
}

/// What one run printed and its exit code.
#[derive(Default)]
pub struct Run {
    pub stdout: String,
    pub stderr: String,
    pub code: i32,
}

/// The collection and the gate's verdict for one payload (`verdict(config, payload)`).
pub struct Verdict {
    pub matched: Vec<JsStr>,
    pub decls: JsValue,
    pub owners: JsValue,
    pub decision: Decision,
    /// `--pressure` as given, None when the pressure is unknown.
    pub pressure: Option<String>,
    /// The tier each matched doc that declares `tiers` is decided under (`null` = none reached),
    /// in matched order.
    pub tiers: Vec<(JsStr, JsValue)>,
}

/// The window `--pressure` simulates: large enough that this action's own size moves nothing.
const SIMULATED_WINDOW: f64 = 1e9;

fn verdict(h: &Host, config: &JsValue, payload: &JsValue, simulated: Option<&str>) -> Result<Verdict, String> {
    let mut corpus = Corpus::default();
    let writer = Writer::new(h, std::process::id());
    let acc = collect_all(&mut Collect { host: h, corpus: &mut corpus, writer: &writer }, config, payload).map_err(|e| e.error)?;
    let (decls, owners) = (JsValue::Object(acc.decls.clone()), JsValue::Object(acc.owner.clone()));
    let size = |d: &JsStr| acc.bodies.get(d).and_then(JsValue::as_str).map_or(0.0, |b| b.len() as f64);
    // WARNING: without `--pressure` the window is UNKNOWN and no tier is active (said, never guessed).
    let pressure = simulated.and_then(|p| ctxroute_cost::percent(Some(&JsValue::from(p))));
    let meter = match pressure {
        Some(p) => Meter { size: &size, session: (p / 100.0) * SIMULATED_WINDOW, window: Some(SIMULATED_WINDOW) },
        None => Meter { size: &size, session: 0.0, window: None },
    };
    let state = JsValue::Object(JsObject::new());
    let after = payload.field("after");
    let g = Gesture { config, decls: &decls, state: &state, turn_count: &JsValue::Number(0.0), owners: &owners, tool: payload.field("toolName"), facts: None, after: (!matches!(after, JsValue::Undefined)).then_some(after) };
    let decision = decide(&g, &acc.matched, Some(&meter));
    // The tier of each matched doc, through the gate's own cascade, never re-derived.
    let tiers = acc
        .matched
        .iter()
        .filter_map(|d| {
            let declared = ctxroute_gate::resolve_setting("tiers", config, &ctxroute_jsops::prop(&decls, d), &ctxroute_jsops::prop(&owners, d));
            if declared == JsValue::Null {
                return None;
            }
            let reached = ctxroute_cost::active_tier(declared.items(), pressure).map_or(JsValue::Null, |t| t.field("share").clone());
            Some((d.clone(), reached))
        })
        .collect();
    Ok(Verdict { matched: acc.matched.clone(), decls, owners, decision, pressure: simulated.map(str::to_string), tiers })
}

/// `findDoc(fragment)`: the first doc of the file corpus whose id contains the fragment.
fn find_doc(h: &Host, fragment: &str) -> Option<(String, String)> {
    let n = fragment.replace('\\', "/").to_lowercase();
    let docs = Corpus::default().read_corpus(&file_docs_dir(h).to_utf8_lossy(), "docs/").unwrap_or(JsValue::Array(Vec::new()));
    docs.as_array()?.iter().find(|d| text(d.field("doc")).to_lowercase().contains(&n)).map(|d| (text(d.field("doc")), text(d.field("text"))))
}

fn body(h: &Host, a: &args::Args, out: &mut Run) -> Result<(), String> {
    let config = load_config(h);
    let cwd = a.cwd.as_ref().map_or(JsValue::Undefined, |c| JsValue::from(c.as_str()));
    let after = a.after.clone().unwrap_or(JsValue::Undefined);
    let payload = object(vec![("toolName", JsValue::from(a.tool_name.as_str())), ("toolInput", a.tool_input.clone()), ("cwd", cwd), ("after", after)]);
    let res = verdict(h, &config, &payload, a.pressure.as_deref())?;
    let mut diag = None;
    if let Some(fragment) = a.doc.as_deref() {
        let Some((doc, doc_text)) = find_doc(h, fragment) else {
            out.stderr.push_str(&format!("doc not found in the file corpus: {fragment}\n"));
            out.code = 2;
            return Ok(());
        };
        diag = Some(diagnose::diagnose(&doc, &doc_text, &payload));
    }
    let printed = if a.json { render::json_report(a, &res, diag.as_ref()) } else { render::text_report(a, &res, diag.as_ref(), &config)? };
    out.stdout.push_str(&printed);
    out.stdout.push('\n');
    Ok(())
}

pub fn run(h: &Host, argv: &[String], cwd: String) -> Run {
    let a = args::parse_args(argv, cwd);
    let mut out = Run::default();
    if let Some(bad) = a.bad {
        out.stderr.push_str(&format!("{bad}\n"));
        out.code = 2;
        return out;
    }
    if let Err(e) = body(h, &a, &mut out) {
        out.stderr.push_str(&format!("[explain] TOOL FAILURE (this is NOT a verdict on the engine): {e}\n  corpus read: {}\n", file_docs_dir(h).to_utf8_lossy()));
        out.code = 2;
    }
    out
}
