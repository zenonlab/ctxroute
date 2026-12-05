//! Port of `tools/wiring-generate.js`: measures the machine (root, frames, lane, consumers,
//! endpoint), lets `wiring-plan` decide, then emits the neutral list (`--out`), the harness
//! document in its declared format (`--document`), or splices a real wiring (`--write`).
//! The repository wired is `CTXROUTE_REPO_DIR`, else the install root measured from the binary
//! (decision D53): its `wiring.json` is the default manifest and its `src/hooks` the place the
//! state consumers are DERIVED from, exactly as Node reads them beside its own file.
//! Every command lane declaration spawns THIS binary (`<binary> hook <x>`, `<binary> doctor`,
//! `<binary> corpus-tools lint-corpus`, table `ctxroute_wiring::programs`), never `node`; the
//! binary's path is measured by `current_exe` and one `--write` replaces the Node declarations
//! of a settings.json written by Node.
//! WARNING: never write a wiring outside `--write`, and never without `splice_write`'s guards.

use ctxroute_jsops::{to_js_string, truthy};
use ctxroute_jsvalue::{Indent, JsStr, JsValue, object, parse, quote, stringify, syntax_message};
use ctxroute_paths::runtime::{Host, config_path, http_endpoint, http_listen_endpoints};
use ctxroute_wiring::dialect::{dialect, splice_obstacle};
use ctxroute_wiring::plan::plan;
use ctxroute_wiring::render::{render, serialize};

use crate::fsmsg;
use crate::splice_write::write;

/// `p.split(path.sep).join('/')`.
pub fn posix(p: &str) -> String {
    if cfg!(windows) { p.replace('\\', "/") } else { p.to_string() }
}

fn js(v: &JsValue) -> String {
    to_js_string(v).to_utf8_lossy()
}

/// `flag(name)`: the value after the first `--name`, unless absent or itself a flag.
fn flag<'a>(args: &'a [String], name: &str) -> Option<&'a str> {
    let i = args.iter().position(|a| *a == format!("--{name}"))?;
    args.get(i + 1).map(String::as_str).filter(|v| !v.starts_with('-'))
}

/// The repository wired (decision D53), resolved like Node's `path.resolve(__dirname, '..')`.
pub fn repo_root(h: &Host) -> String {
    let root = h.var("CTXROUTE_REPO_DIR").unwrap_or_else(|| h.root.clone());
    h.resolve(&[&root]).to_utf8_lossy()
}

/// The program every emitted command starts with: THIS binary, measured by the OS
/// (`current_exe`), written with forward slashes as Node writes `C:/...` paths into a wiring.
/// WARNING: measured, never typed and never read from an argument: a wiring that names a binary
/// other than the one that generated it names a program nobody proved exists. Unknown is a
/// named refusal, never a fall back to `node`.
fn program_path() -> Result<String, String> {
    let exe = std::env::current_exe().map_err(|e| format!("the running binary's own path is unknown ({e}), so no command can name it \u{2014} refusing to emit a wiring that spawns a guessed program"))?;
    Ok(posix(&exe.to_string_lossy()))
}

/// `deriveStateConsumers(root)`: the hooks whose source calls `clientLane(`, sorted.
fn derive_state_consumers(root: &str) -> Result<Vec<String>, String> {
    let dir = std::path::Path::new(root).join("src").join("hooks");
    let Ok(entries) = ctxroute_sys::dir::read_dir(&dir) else {
        return Err(format!("src/hooks is unreadable under {} \u{2014} the state consumers cannot be derived, and guessing them is what produced the defect this tool closes", posix(root)));
    };
    let mut found: Vec<String> = entries
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|f| f.ends_with(".js"))
        .filter(|f| std::fs::read(dir.join(f)).is_ok_and(|b| calls_client_lane(&String::from_utf8_lossy(&b))))
        .collect();
    // JS `sort()`: UTF-16 code-unit order.
    found.sort_by(|a, b| a.encode_utf16().cmp(b.encode_utf16()));
    if found.is_empty() {
        return Err("no state consumer found in src/hooks \u{2014} either the derivation is broken or the lane no longer exists; both are refusals, never a wiring generated as if the lane were empty".into());
    }
    Ok(found)
}

/// `/clientLane\s*\(/`.
pub fn calls_client_lane(src: &str) -> bool {
    src.match_indices("clientLane").any(|(i, w)| src[i + w.len()..].trim_start_matches(crate::units_pure::js_space).starts_with('('))
}

/// `path.basename(p)`.
fn basename(p: &str) -> &str {
    let cut = if cfg!(windows) { p.rfind(['/', '\\']) } else { p.rfind('/') };
    cut.map_or(p, |i| &p[i + 1..])
}

fn read_json(path: &str) -> Result<JsValue, String> {
    let text = JsStr::from(fsmsg::read_text(path)?.as_str());
    parse(&text).map_err(|_| syntax_message(&text).unwrap_or_default())
}

/// `frames`, `afterFrames`, the `wrapUp` opt-in: read in Node's order, a throw stops the reads.
fn config_facts(h: &Host) -> (Option<f64>, JsValue, bool) {
    let Ok(cfg) = config_path(h).map_err(|_| ()).and_then(|p| read_json(&p.to_utf8_lossy()).map_err(|_| ())) else {
        return (None, JsValue::Undefined, false);
    };
    if matches!(cfg, JsValue::Null) {
        return (None, JsValue::Undefined, false);
    }
    let frames = cfg.field("frames").as_f64().filter(|f| f.fract() == 0.0 && f.is_finite() && *f >= 1.0);
    let wrap = ctxroute_wrapup::settings::settings_of(cfg.field("wrapUp"));
    (frames, cfg.field("afterFrames").clone(), truthy(wrap.field("enabled")))
}

pub fn run(h: &Host, args: &[String], stdout: &mut String, stderr: &mut String) -> Result<(), String> {
    let (out, target, document) = (flag(args, "out"), flag(args, "write"), flag(args, "document"));
    let modes = [out, target, document].iter().filter(|m| m.is_some_and(|v| !v.is_empty())).count();
    if modes == 0 {
        return Err("one of --out <file> (the neutral declaration list), --document <file> (the harness-shaped wiring, in its own format) or --write <settings.json> (splice into a real wiring) is required".into());
    }
    if modes > 1 {
        return Err("--out, --document and --write are exclusive: emitting a list, emitting a document and modifying a wiring are three different acts, and they are typed separately on purpose".into());
    }
    if out.is_some_and(|o| basename(o).to_lowercase() == "settings.json") {
        return Err("--out may not be named settings.json: the fragment mode is read-only towards the operator's configuration, and --write is the flag that says otherwise".into());
    }
    let repo = repo_root(h);
    let manifest_path = flag(args, "manifest").filter(|m| !m.is_empty()).map_or_else(|| h.join(&[&JsStr::from(repo.as_str()), &JsStr::from("wiring.json")]).to_utf8_lossy(), str::to_string);
    let manifest = read_json(&manifest_path).map_err(|e| format!("unreadable manifest {}: {e}", posix(&manifest_path)))?;
    let Some(settings) = flag(args, "settings").filter(|s| !s.is_empty()).or(target) else {
        return Err("--settings <path> is required: it is what `{settings}` expands to, and inventing it would wire a doctor that audits a file nobody executes".into());
    };
    let (frames, after_frames, wrap_up) = config_facts(h);
    let Some(frames) = frames else {
        return Err("`frames` is not declared in ctxroute-config.json \u{2014} the bandwidth of one action has no default here: a guessed frame count silently changes what a gesture can deliver".into());
    };
    let lane_flag = ctxroute_hooks::client::LANE_FLAG;
    let endpoint = http_endpoint(h)?;
    let endpoints: Vec<JsValue> = http_listen_endpoints(h)?.into_iter().map(|(host, port)| object(vec![("host", JsValue::String(host)), ("port", JsValue::Number(port))])).collect();
    let root = flag(args, "root").filter(|r| !r.is_empty()).map_or_else(|| posix(&repo), str::to_string);
    let root = root.trim_end_matches('/').to_string();
    let consumers = derive_state_consumers(&repo)?;
    let program = program_path()?;
    let machine = object(vec![
        ("program", JsValue::from(program.as_str())),
        ("root", JsValue::from(root.as_str())),
        ("frames", JsValue::Number(frames)),
        ("afterFrames", after_frames),
        ("optIns", object(vec![("wrapUp", JsValue::Bool(wrap_up))])),
        ("host", JsValue::String(endpoint.host.clone())),
        ("port", JsValue::Number(endpoint.port)),
        ("endpoints", JsValue::Array(endpoints)),
        ("routePath", JsValue::from(ctxroute_profile::ROUTES.gate)),
        ("laneFlag", JsValue::from(lane_flag)),
        ("stateConsumers", JsValue::Array(consumers.iter().map(|c| JsValue::from(c.as_str())).collect())),
        ("settingsPath", JsValue::from(settings)),
    ]);
    let declarations = plan(&manifest, &machine)?;
    let d = dialect(&manifest)?;
    let name = quote(d.field("name"));
    if let Some(target) = target {
        let obstacle = splice_obstacle(&d);
        let mode = d.field("write").field("mode");
        if mode.as_str().is_none_or(|m| *m != JsStr::from("splice")) {
            return Err(format!(
                "{name} declares `write.mode: {}`, so --write is REFUSED for this manifest.\n  Declared reason: {}\n  Emit the block with --document <file> and paste it, which is an honest delivery: a half-written wiring is worse than none.",
                quote(mode),
                js(d.field("write").field("reason"))
            ));
        }
        if let Some(obstacle) = obstacle {
            return Err(format!("{name} declares `write.mode: \"splice\"` and its wiring cannot be spliced: {obstacle}.\n  Declare `write.mode: \"fragment\"` with its reason, and emit the block with --document <file>."));
        }
        let layout = d.field("layout");
        let first = layout.field("container").as_array().and_then(|c| c.first()).cloned().unwrap_or(JsValue::Undefined);
        let shape = object(vec![("rootKey", first), ("entriesKey", layout.field("entriesKey").clone()), ("matcherKey", layout.field("matcherKey").clone())]);
        let (removed, written) = write(target, &declarations, &root, Some(&program), &shape, stdout)?;
        stdout.push_str(&format!("{} declaration(s) replaced by {} -> {}\n", ctxroute_jsvalue::number_to_string(removed), ctxroute_jsvalue::number_to_string(written), posix(target)));
        return Ok(());
    }
    let quiet = args.iter().any(|a| a == "--quiet");
    if let Some(document) = document {
        let rendered = render(&JsValue::Array(declarations.clone()), &d)?;
        let text = serialize(rendered.field("document"), d.field("format"))?;
        fsmsg::write(document, &text)?;
        let skipped = rendered.field("skipped").items().to_vec();
        if !skipped.is_empty() {
            let events: Vec<String> = rendered.field("skippedEvents").items().iter().map(js).collect();
            let lines: String = skipped.iter().map(|x| format!("    {}: {}\n", js(x.field("event")), js(if truthy(x.field("command")) { x.field("command") } else { x.field("url") }))).collect();
            stderr.push_str(&format!(
                "wiring-generate: {} declaration(s) SKIPPED \u{2014} {name} has no {} event:\n{lines}  Those paths are not wired on this harness. That is a harness capability gap, stated here; it is never bodged onto a neighbouring event.\n",
                skipped.len(),
                events.join(", ")
            ));
        }
        if !quiet {
            stdout.push_str(&format!("{} declaration(s) as {} for {} -> {}\n", declarations.len() - skipped.len(), js(d.field("format")), js(d.field("name")), posix(document)));
        }
        return Ok(());
    }
    let out = out.unwrap_or_default();
    let fragment = object(vec![
        ("generatedBy", JsValue::from("tools/wiring-generate.js")),
        ("manifest", JsValue::from(basename(&manifest_path))),
        ("declarations", JsValue::Array(declarations.clone())),
    ]);
    fsmsg::write(out, &format!("{}\n", stringify(&fragment, Indent::Spaces(2)).unwrap_or_default()))?;
    if !quiet {
        stdout.push_str(&format!("{} framework declaration(s) -> {}\n", declarations.len(), posix(out)));
    }
    Ok(())
}
