//! Port of `tools/lint-corpus.js`: the FLEET audit (every doc validated, ghost docs, MCP
//! servers without doc, project-anchored patterns), errors on stderr, exit 1 on an error, exit 2
//! when no rule loads (a hollow harness proves nothing).
//! WARNING: the rule source is the frontmatters (`readCorpus(<fleet>/docs, 'docs/')`), never a
//! rule file; `validate()` stays the only judge of a declaration (inside `ctxroute-lint`).

use std::path::Path;

use ctxroute_corpus::Corpus;
use ctxroute_jsvalue::{JsStr, JsValue, object};
use ctxroute_lint::fleet::{DEFAULT_LEVEL, analyze, apply_filter, should_scream};
use ctxroute_paths::runtime::{Host, config_path, docs_dir, fleet_hooks_dir};
use ctxroute_sources::loader::rules_from_corpus;

use crate::fleet_read::{declaration_of, has_source_tag, list_md_files, mcp_servers, project_roots, read_json};
use crate::out::{Out, js};

struct Collected {
    state: JsValue,
    level: JsValue,
    docs: usize,
    rules: usize,
    servers: usize,
}

fn collect(h: &Host, out: &mut Out) -> Result<Option<Collected>, String> {
    let hooks = fleet_hooks_dir(h);
    let docs_root = h.join(&[&hooks, &JsStr::from("docs")]).to_utf8_lossy();
    let home = h.var("CTXROUTE_HOME").unwrap_or_else(|| h.home.clone()).to_utf8_lossy();
    let corpus = Corpus::default().read_corpus(&docs_root, "docs/").unwrap_or(JsValue::Array(Vec::new()));
    let rules = rules_from_corpus(&corpus, &JsValue::Undefined);
    if rules.is_empty() {
        out.err(&format!("\u{1f6a8} lint-corpus: NO rule loaded from the frontmatters of {docs_root}"));
        out.err("   The lint can prove NOTHING in this state (hollow harness). Check CTXROUTE_FLEET_HOOKS_DIR.");
        return Ok(None);
    }
    let mut per_doc: Vec<(JsStr, Vec<JsValue>)> = Vec::new();
    for r in &rules {
        let (Some(doc), Some(_)) = (r.field("doc").as_str(), r.field("pattern").as_str()) else { continue };
        match per_doc.iter_mut().find(|(d, _)| d == doc) {
            Some((_, list)) => list.push(r.clone()),
            None => per_doc.push((doc.clone(), vec![r.clone()])),
        }
    }
    let on_disk: Vec<String> = list_md_files(Path::new(&docs_root)).iter().map(|rel| format!("docs/{rel}")).collect();
    let docs: Vec<JsValue> = on_disk
        .iter()
        .map(|rel| {
            let file = h.join(&[&hooks, &JsStr::from(rel.as_str())]).to_utf8_lossy();
            let rules_of = per_doc.iter().find(|(d, _)| *d == JsStr::from(rel.as_str())).map(|(_, l)| l);
            object(vec![
                ("filePath", JsValue::from(rel.as_str())),
                ("declaration", declaration_of(&file, rules_of)),
                ("tagSourceEnDur", JsValue::Bool(has_source_tag(&file))),
            ])
        })
        .collect();
    let ghosts: Vec<JsValue> = per_doc.iter().filter(|(d, _)| !on_disk.iter().any(|o| JsStr::from(o.as_str()) == *d)).map(|(d, _)| JsValue::String(d.clone())).collect();
    let config = read_json(&config_path(h)?.to_utf8_lossy()).filter(ctxroute_jsops::truthy).unwrap_or_else(|| object(vec![]));
    let mcp_dir = docs_dir(h)?.to_utf8_lossy();
    let documented: Vec<JsValue> = match ctxroute_sys::dir::read_dir(&mcp_dir) {
        Ok(entries) => entries.flatten().filter_map(|e| e.file_name().to_string_lossy().strip_suffix(".md").map(|n| JsValue::from(n))).collect(),
        Err(_) => Vec::new(),
    };
    let servers = mcp_servers(Path::new(&home));
    let declared = match config.field("filterList") {
        JsValue::Array(a) => JsValue::Array(a.clone()),
        _ => JsValue::Array(Vec::new()),
    };
    let level = match config.field("lint") {
        l if ctxroute_jsops::truthy(l) && ctxroute_jsops::truthy(l.field("level")) => l.field("level").clone(),
        _ => JsValue::from(DEFAULT_LEVEL),
    };
    let n_docs = docs.len();
    let n_servers = servers.len();
    let state = object(vec![
        ("docs", JsValue::Array(docs)),
        ("ghostDocs", JsValue::Array(ghosts)),
        ("mcpServers", JsValue::Array(servers)),
        ("documentedServers", JsValue::Array(documented)),
        ("declaredServers", declared),
        ("projectRoots", JsValue::Array(project_roots(&config))),
    ]);
    Ok(Some(Collected { state, level, docs: n_docs, rules: rules.len(), servers: n_servers }))
}

pub fn run(h: &Host, args: &[String]) -> Out {
    let mut out = Out::default();
    let quiet = args.iter().any(|a| a == "--quiet");
    let level_at = args.iter().position(|a| a == "--level");
    let collected = match collect(h, &mut out) {
        Ok(Some(c)) => c,
        Ok(None) => {
            out.code = 2;
            return out;
        }
        Err(e) => {
            // Node throws here, uncaught: a stack trace and exit 1.
            out.err(&format!("Error: {e}"));
            out.code = 1;
            return out;
        }
    };
    let level = match level_at {
        Some(i) => args.get(i + 1).map_or(JsValue::Undefined, |l| JsValue::from(l.as_str())),
        None => collected.level.clone(),
    };
    let findings = apply_filter(&JsValue::Array(analyze(&collected.state)), &level);
    let is_error = |c: &JsValue| c.field("level").as_str().is_some_and(|l| *l == JsStr::from("error"));
    let errors = findings.iter().filter(|c| is_error(c)).count();
    if !quiet {
        out.log(&format!("fleet lint \u{2014} {} docs, {} rules, {} MCP servers\n", collected.docs, collected.rules, collected.servers));
    }
    for c in &findings {
        let mark = if is_error(c) { "\u{2717}" } else { "\u{26a0}" };
        let line = format!("  {mark} [{}] {}\n      {}", js(c.field("code")), js(c.field("target")), js(c.field("message")));
        if is_error(c) {
            out.err(&line);
        } else if !quiet {
            out.log(&line);
        }
    }
    if should_scream(&JsValue::Array(findings.clone())) {
        out.err(&format!("\n\u{1f6a8} {errors} error(s) \u{2014} a doc that fails to arrive where it is owed, and nobody would see it."));
        out.code = 1;
        return out;
    }
    if !quiet {
        out.log(&if findings.is_empty() { "\n\u{2705} healthy fleet".to_string() } else { format!("\n{} warning(s), 0 error", findings.len()) });
    }
    out
}
