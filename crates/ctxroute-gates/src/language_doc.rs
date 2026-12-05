//! G24: the maintainer's language doc (the one doc every context receives at start) stays at most
//! `LANGUAGE_DOC_MAX` characters AND names every word of the vocabulary.
//! WHY HERE and not in a live guard: the ceiling is an internal target of the language itself. It
//! can only be broken when the language changes (a new word), which happens in THIS repository,
//! so it is judged before publishing (`tools/ci-probe.sh` runs `cargo gates`), never on every
//! write of the machine (maintainer decision, 2026-12-05).
//! WARNING: the ceiling is fixed by the maintainer ("2,800 characters, never exceeded"). NEVER
//! raise it: a new word is paid for by densifying the doc, or by moving a usage rule to a doc
//! delivered at the gesture. The word list is DERIVED from `known_keys()`, never copied.

use crate::report::Report;

pub const LANGUAGE_DOC_MAX: usize = 2800;
pub const LANGUAGE_DOC_ENV: &str = "CTXROUTE_LANGUAGE_DOC";

/// The doc's path, from the environment. None = not provided: the caller says `unknown` out loud.
pub fn language_doc() -> Result<Option<(String, String)>, String> {
    let Some(path) = std::env::var_os(LANGUAGE_DOC_ENV) else { return Ok(None) };
    let shown = path.to_string_lossy().into_owned();
    let text = std::fs::read_to_string(&path)
        .map_err(|e| format!("REFUSED: {LANGUAGE_DOC_ENV} is set but unreadable ({e})"))?;
    Ok(Some((shown, text)))
}

/// Pure: the verdict on one doc text against one vocabulary.
pub fn check(text: &str, words: &[&str]) -> Report {
    let mut r = Report::new("G24 language doc", "word(s)");
    let chars = text.chars().count();
    r.note = Some(format!("{chars}/{LANGUAGE_DOC_MAX} characters"));
    if chars > LANGUAGE_DOC_MAX {
        r.violations.push(format!("{chars} characters > {LANGUAGE_DOC_MAX}: densify, never raise the ceiling"));
    }
    for w in words {
        r.examined += 1;
        if !names(text, w) {
            r.violations.push(format!("word `{w}` of the vocabulary is missing from the doc"));
        }
    }
    r
}

/// The doc NAMES a word when it writes it as code: a backtick, the word, then no further word
/// character (`gap` and `gap: {...}` name `gap`; `gaps` and plain gap do not).
fn names(text: &str, word: &str) -> bool {
    let tag = format!("`{word}");
    text.match_indices(&tag)
        .any(|(at, _)| !text[at + tag.len()..].starts_with(|c: char| c.is_alphanumeric() || c == '_'))
}
