//! Port of `tools/language-doc.js`: the `AUTO` blocks of the two language references are
//! GENERATED from the code's own constants (imported here, never copied); without `--write` the
//! tool verifies them and exits 1 on any drift.
//! The two files live in the repository the tool belongs to: `CTXROUTE_REPO_DIR` (the test-only
//! override `doctor.js`/`deploy.js` already read) or else the install root measured from the
//! running binary (decision D53), never a path typed here.

use ctxroute_jsvalue::{JsStr, JsValue, object};
use ctxroute_lint::docfacts::{regenerate, verify, word_list};
use ctxroute_paths::runtime::Host;

use crate::out::{Out, js};

fn words(list: &[&str]) -> String {
    word_list(&JsValue::Array(list.iter().map(|w| JsValue::from(*w)).collect()))
}

/// `facts()`: the three blocks, each derived from the engine's own constants.
pub fn facts() -> JsValue {
    let fm = |k: Vec<&str>| words(&k);
    let vocabulary = format!(
        "File doc keys: {}\n`rules` entry keys: {}\nTriggers: {} \u{b7} tool wildcard `{}` \u{b7} `inject: {}` disarms\nUnknown key \u{21d2} doc REJECTED (never silently ignored).",
        fm(ctxroute_frontmatter::known_keys()),
        words(&ctxroute_frontmatter::RULE_KEYS),
        words(&ctxroute_frontmatter::TRIGGERS),
        ctxroute_frontmatter::WILDCARD,
        ctxroute_frontmatter::INJECT.join("|"),
    );
    let cadence = format!(
        "`mode`: {} \u{b7} `driftUnit`: {}\nCascade: entry > `defaults.{{source}}` > global > framework default.",
        words(&ctxroute_frontmatter::MODES),
        words(&ctxroute_frontmatter::DRIFT_UNITS),
    );
    let bounds = format!(
        "`scope` is BOUNDED: {} nesting levels \u{b7} {} characters.\nBeyond that the value is truncated \u{21d2} `scope` goes mute \u{2014} and `explain.js` says so.",
        ctxroute_match::MAX_DEPTH,
        ctxroute_match::MAX_SIZE,
    );
    let fact = |name: &str, content: String| object(vec![("name", JsValue::from(name)), ("content", JsValue::from(content.as_str()))]);
    JsValue::Array(vec![fact("vocabulary", vocabulary), fact("cadence", cadence), fact("bounds", bounds)])
}

/// The two targets: `docs/framework/language.md` and `LANGUAGE.md` under the repository root.
pub fn targets(h: &Host) -> Vec<String> {
    let root = h.var("CTXROUTE_REPO_DIR").unwrap_or_else(|| h.root.clone());
    let s = JsStr::from;
    vec![
        h.join(&[&root, &s("docs"), &s("framework"), &s("language.md")]).to_utf8_lossy(),
        h.join(&[&root, &s("LANGUAGE.md")]).to_utf8_lossy(),
    ]
}

pub fn run(h: &Host, args: &[String]) -> Out {
    let mut out = Out::default();
    let write = args.iter().any(|a| a == "--write");
    let mut failure = false;
    for path in targets(h) {
        let Ok(bytes) = std::fs::read(&path) else {
            // Node's readFileSync throws, uncaught: exit 1 with what was already said.
            out.err(&format!("Error: ENOENT: no such file or directory, open '{path}'"));
            out.code = 1;
            return out;
        };
        let text = JsValue::from(String::from_utf8_lossy(&bytes).as_ref());
        let f = facts();
        let n = f.as_array().map_or(0, <[JsValue]>::len);
        if write {
            let next = regenerate(&text, &f);
            if JsValue::String(next.clone()) != text {
                if let Err(e) = std::fs::write(&path, next.to_utf8_lossy()) {
                    out.err(&format!("Error: {e}"));
                    out.code = 1;
                    return out;
                }
                out.log(&format!("\u{2705} {n} block(s) regenerated in {path}"));
            } else {
                out.log(&format!("\u{2705} {path} already up to date."));
            }
            continue;
        }
        let verdict = verify(&text, &f);
        if verdict.field("ok") == &JsValue::Bool(true) {
            out.log(&format!("\u{2705} {n} fact(s) match the code in {path}."));
        } else {
            failure = true;
            out.err(&format!("\n\u{274c} {path} STATES what the code contradicts:\n"));
            for d in verdict.field("discrepancies").items() {
                out.err(&format!("  \u{2022} {}\n", js(d)));
            }
        }
    }
    if failure {
        out.err("  Fix: `node tools/language-doc.js --write` (the CODE is authoritative).\n");
    }
    out.code = i32::from(failure);
    out
}
