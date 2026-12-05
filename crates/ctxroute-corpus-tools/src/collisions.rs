//! Port of `tools/check-collisions.js`: the fleet's rule crossings, sorted in three families,
//! as text or as `--json`. Informative: always exit 0 (the verdict belongs to an agent).
//! WARNING: the source is the fleet FRONTMATTERS (`readCorpus(fileDocsDir, 'docs/')`), never a
//! rule file; an unreadable corpus is Node's uncaught throw (exit 1, nothing on stdout).

use ctxroute_corpus::Corpus;
use ctxroute_jsvalue::{Indent, JsValue, object, quote, stringify};
use ctxroute_lint::collisions::find_collisions;
use ctxroute_paths::runtime::{Host, file_docs_dir};
use ctxroute_sources::loader::rules_from_corpus;

use crate::out::{Out, js};

const RESET: &str = "\x1b[0m";
const DIM: &str = "\x1b[2m";
const BOLD: &str = "\x1b[1m";
const GREEN: &str = "\x1b[32m";
const YELLOW: &str = "\x1b[33m";
const RED: &str = "\x1b[31m";

fn label(cat: &str) -> String {
    match cat {
        "probable_parent_child" => format!("{GREEN}\u{2713} Probable parent/child{RESET} (often legitimate)"),
        "ambiguous" => format!("{YELLOW}\u{2753} Ambiguous{RESET} (to inspect)"),
        _ => format!("{RED}\u{26a0} Potential duplicate{RESET} (to investigate)"),
    }
}

fn scope_suffix(scope: &JsValue) -> String {
    if ctxroute_jsops::truthy(scope) { format!(" (scope: {})", quote(scope)) } else { String::new() }
}

pub fn run(h: &Host, args: &[String]) -> Out {
    let mut out = Out::default();
    let dir = file_docs_dir(h);
    let corpus = match Corpus::default().read_corpus(&dir.to_utf8_lossy(), "docs/") {
        Ok(c) => c,
        Err(e) => {
            out.err(&format!("Error: {e} (reading {})", dir.to_utf8_lossy()));
            out.code = 1;
            return out;
        }
    };
    let rules = rules_from_corpus(&corpus, &JsValue::Undefined);
    let collisions = find_collisions(&rules);
    if args.iter().any(|a| a == "--json") {
        let report = object(vec![("total_rules", JsValue::Number(rules.len() as f64)), ("collisions", JsValue::Array(collisions))]);
        out.log(&stringify(&report, Indent::Spaces(2)).unwrap_or_default());
        return out;
    }
    out.log(&format!("{BOLD}Documentation cross-over detection{RESET}"));
    out.log(&format!("{DIM}Source: frontmatters from {} ({} rules){RESET}\n", dir.to_utf8_lossy(), rules.len()));
    if collisions.is_empty() {
        out.log(&format!("{GREEN}No cross-over detected.{RESET}"));
        return out;
    }
    for cat in ["probable_parent_child", "ambiguous", "potential_duplicate"] {
        let group: Vec<&JsValue> = collisions.iter().filter(|c| c.field("classification").as_str().is_some_and(|s| *s == cat.into())).collect();
        if group.is_empty() {
            continue;
        }
        out.log(&format!("{BOLD}{}{RESET}  \u{2014}  {} case(s)\n", label(cat), group.len()));
        for (i, c) in group.iter().enumerate() {
            out.log(&format!("  [{}] {BOLD}{}{RESET}  \u{2194}  {BOLD}{}{RESET}", i + 1, js(c.field("pattern_a")), js(c.field("pattern_b"))));
            out.log(&format!("      {DIM}A : {}{}{RESET}", js(c.field("doc_a")), scope_suffix(c.field("scope_a"))));
            out.log(&format!("      {DIM}B : {}{}{RESET}", js(c.field("doc_b")), scope_suffix(c.field("scope_b"))));
            out.log(&format!("      {DIM}{}{RESET}\n", js(c.field("hint"))));
        }
    }
    out.log(&format!("{DIM}Total: {} cross-overs. Final verdict = AGENT (0-human) \u{2014} the script sorts, an LLM decides, never a human.{RESET}", collisions.len()));
    out
}
