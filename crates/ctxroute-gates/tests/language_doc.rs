//! G24 seen red: a doc over the ceiling, a doc missing one word, and the empty vocabulary.

use ctxroute_gates::language_doc::{LANGUAGE_DOC_MAX, check};

fn doc_naming(words: &[&str]) -> String {
    words.iter().map(|w| format!("`{w}` ")).collect()
}

#[test]
fn a_doc_naming_every_word_under_the_ceiling_is_green() {
    let words = ctxroute_frontmatter::known_keys();
    assert!(check(&doc_naming(&words), &words).passed());
}

#[test]
fn one_character_over_the_ceiling_is_red() {
    let words = ctxroute_frontmatter::known_keys();
    let mut text = doc_naming(&words);
    text.push_str(&"e".repeat(LANGUAGE_DOC_MAX + 1 - text.chars().count()));
    assert_eq!(text.chars().count(), LANGUAGE_DOC_MAX + 1);
    assert!(!check(&text, &words).passed());
    text.pop();
    assert!(check(&text, &words).passed(), "exactly the ceiling is allowed");
}

#[test]
fn characters_are_counted_not_bytes() {
    let words = ["match"];
    let text = format!("`match` {}", "\u{e9}".repeat(LANGUAGE_DOC_MAX - 8));
    assert!(text.len() > LANGUAGE_DOC_MAX);
    assert!(check(&text, &words).passed());
}

#[test]
fn a_missing_word_of_the_vocabulary_is_red() {
    let words = ctxroute_frontmatter::known_keys();
    let text = doc_naming(&words).replace("`gap`", "gap `gaps` `gap_x`");
    let r = check(&text, &words);
    assert!(!r.passed());
    assert!(r.violations.iter().any(|v| v.contains("`gap`")));
    let written_with_its_value = doc_naming(&words).replace("`gap`", "`gap: {\"chars\":1}`");
    assert!(check(&written_with_its_value, &words).passed());
}

#[test]
fn an_empty_vocabulary_judges_nothing_and_is_red() {
    assert!(!check("anything", &[]).passed());
}

/// The maintainer's real doc, when `CTXROUTE_LANGUAGE_DOC` names it (`cargo gates` judges it the
/// same way and says `unknown` when it is absent; the publishing probe refuses without it).
#[test]
fn the_doc_named_by_the_environment_passes() {
    let Some((path, text)) = ctxroute_gates::language_doc::language_doc().unwrap() else { return };
    let r = check(&text, &ctxroute_frontmatter::known_keys());
    assert!(r.passed(), "{path}: {}", r.render());
}
