//! Port of `tools/scope-reach.js`: would giving `scope` the universe of `exclude` (the tool
//! name) change any real rule? Measured on the real transcripts, never on a hand-written list.
//! WARNING: TRI-STATE: no doc corpus, no transcript corpus, or transcripts yielding no tool call
//! are three distinct NOT MEASURED answers with exit 2, never a 0 that reads as good news.

use std::path::Path;

use ctxroute_corpus::Corpus;
use ctxroute_jsvalue::{JsStr, JsValue};
use ctxroute_lint::reach::{collides, patterns, tool_names_from};
use ctxroute_paths::runtime::{Host, config_path, file_docs_dir, transcripts_dir};
use ctxroute_sources::loader::rules_from_corpus;

use crate::out::{Out, js};

struct Measurement {
    names: Vec<JsStr>,
    files: usize,
    units: usize,
}

fn walk(dir: &Path, m: &mut Measurement) -> std::io::Result<()> {
    for e in ctxroute_sys::dir::read_dir(dir)? {
        let e = e?;
        let p = dir.join(e.file_name());
        if e.file_type()?.is_dir() {
            walk(&p, m)?;
            continue;
        }
        if !e.file_name().to_string_lossy().ends_with(".jsonl") {
            continue;
        }
        m.files += 1;
        let text = JsStr::from(String::from_utf8_lossy(&std::fs::read(&p)?).as_ref());
        // `text.length`: UTF-16 code units, what Node adds up under the name "octets".
        m.units += text.len();
        for n in tool_names_from(&JsValue::String(text)) {
            if !m.names.contains(&n) {
                m.names.push(n);
            }
        }
    }
    Ok(())
}

/// `observedToolNames(root)`: None when there is nothing to measure.
fn observed(root: &Path) -> std::io::Result<Option<Measurement>> {
    if !root.exists() {
        return Ok(None);
    }
    let mut m = Measurement { names: Vec::new(), files: 0, units: 0 };
    walk(root, &mut m)?;
    Ok((m.files > 0 && !m.names.is_empty()).then_some(m))
}

fn config_of(h: &Host) -> JsValue {
    let Ok(p) = config_path(h) else { return JsValue::Undefined };
    std::fs::read(p.to_utf8_lossy()).ok().and_then(|b| ctxroute_jsvalue::parse(&JsStr::from(String::from_utf8_lossy(&b).as_ref())).ok()).unwrap_or(JsValue::Undefined)
}

pub fn run(h: &Host, _args: &[String]) -> Out {
    let mut out = Out::default();
    let docs = file_docs_dir(h).to_utf8_lossy();
    if !Path::new(&docs).exists() {
        out.log(&format!("NOT MEASURED \u{2014} no fleet corpus at {docs}"));
        out.code = 2;
        return out;
    }
    let corpus = match Corpus::default().read_corpus(&docs, "") {
        Ok(c) => c,
        Err(e) => {
            out.err(&format!("Error: {e}"));
            out.code = 1;
            return out;
        }
    };
    let rules = rules_from_corpus(&corpus, &JsValue::Undefined);
    let config = config_of(h);
    let transcripts = transcripts_dir(h).to_utf8_lossy();
    if !Path::new(&transcripts).exists() {
        out.log(&format!("NOT MEASURED \u{2014} no transcript corpus at {transcripts}"));
        out.log("  (resolved by paths.transcriptsDir(); override CTXROUTE_TRANSCRIPTS_DIR)");
        out.log("The tool names cannot be derived, and this tool NEVER falls back to a");
        out.log("hand-written list (that is defect 48).");
        out.code = 2;
        return out;
    }
    let m = match observed(Path::new(&transcripts)) {
        Ok(Some(m)) => m,
        Ok(None) => {
            out.log(&format!("NOT MEASURED \u{2014} transcript corpus at {transcripts} yielded no tool call."));
            out.log("The `\"type\":\"tool_use\"` anchor no longer matches: the shape changed, the");
            out.log("harness did not stop calling tools. NEVER report 0 here.");
            out.code = 2;
            return out;
        }
        Err(e) => {
            out.err(&format!("Error: {e}"));
            out.code = 1;
            return out;
        }
    };
    let mut entries: Vec<(String, JsValue)> = rules.iter().map(|r| (format!("doc:{}", js(r.field("doc"))), r.field("scope").clone())).collect();
    if let JsValue::Object(skills) = if ctxroute_jsops::truthy(&config) { config.field("skills").clone() } else { JsValue::Undefined } {
        for (name, e) in skills.iter() {
            let name = name.to_utf8_lossy();
            entries.push((format!("skill:{name}"), e.field("scope").clone()));
            if let JsValue::Array(sub) = e.field("rules") {
                for sr in sub {
                    entries.push((format!("skill:{name}/rule"), sr.field("scope").clone()));
                }
            }
        }
    }
    let tools = JsValue::texts(&m.names);
    let mut with_scope = 0;
    let mut hits: Vec<(String, JsStr, Vec<String>)> = Vec::new();
    for (src, scope) in &entries {
        let pats = patterns(scope);
        if pats.is_empty() {
            continue;
        }
        with_scope += 1;
        for p in pats {
            let motif = JsValue::String(p.clone());
            let touches: Vec<String> = tools.items().iter().filter(|t| collides(&motif, t)).map(js).collect();
            if !touches.is_empty() {
                hits.push((src.clone(), p, touches));
            }
        }
    }
    let mb = (m.units as f64 / 1e6 + 0.5).floor();
    out.log(&format!("MEASURED on {} transcript(s), {} MB, {} distinct tool names.", m.files, mb, tools.items().len()));
    out.log(&format!("rules in the real corpus : {}", entries.len()));
    out.log(&format!("carrying a `scope`       : {with_scope}"));
    out.log(&format!("patterns living INSIDE a real tool name : {}", hits.len()));
    for (src, motif, touches) in &hits {
        let shown: Vec<&str> = touches.iter().take(6).map(String::as_str).collect();
        out.log(&format!("  {src}  pattern \"{}\"  ->  {}", motif.to_utf8_lossy(), shown.join(", ")));
    }
    if !hits.is_empty() {
        out.log("");
        out.log("=> Each line is a rule whose `scope` would START being satisfied by the mere NAME");
        out.log("   of a tool if `scope` were given the universe of `exclude`. Whether that is");
        out.log("   LEGITIMATE (the author meant the tool) or PARASITIC (they meant a path) is a");
        out.log("   JUDGEMENT \u{2014} read the rule. On 2026-08-20 the single hit was parasitic and the");
        out.log("   widening was REFUSED (REFACTOR-PLAN 59).");
    }
    out
}
