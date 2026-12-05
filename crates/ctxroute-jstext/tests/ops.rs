//! The ECMAScript index rules, written from the spec and checked on their edge cases.

use ctxroute_jstext::JsStr;

fn s(x: &str) -> JsStr {
    JsStr::from(x)
}

#[test]
fn length_counts_utf16_code_units() {
    assert_eq!(s("a\u{1F600}b").len(), 4);
    assert_eq!(JsStr::from_units(vec![0xD800]).to_utf8_lossy(), "\u{FFFD}");
}

#[test]
fn slice_and_substring_follow_the_spec() {
    let x = s("abcdef");
    assert_eq!(x.slice(1, Some(3)), s("bc"));
    assert_eq!(x.slice(-2, None), s("ef"));
    assert_eq!(x.slice(4, Some(2)), s(""));
    assert_eq!(x.slice(-100, Some(100)), x);
    assert_eq!(x.substring(4, Some(2)), s("cd"));
    assert_eq!(x.substring(-3, Some(2)), s("ab"));
}

#[test]
fn search_follows_the_spec() {
    let x = s("abcabc");
    assert_eq!(x.index_of(&s("c"), 0), 2);
    assert_eq!(x.index_of(&s("c"), 3), 5);
    assert_eq!(x.index_of(&s("z"), 0), -1);
    assert_eq!(x.index_of(&s(""), 99), 6);
    assert_eq!(x.last_index_of(&s("ab")), 3);
    assert!(x.includes(&s("ca")) && x.starts_with(&s("ab")) && x.ends_with(&s("bc")));
    assert_eq!(s("a,,b").split(&s(",")), vec![s("a"), s(""), s("b")]);
    assert_eq!(JsStr::join(&[s("a"), s("b")], &s("/")), s("a/b"));
}

#[test]
fn compare_is_code_unit_order() {
    assert!(s("\u{FF5E}") > s("\u{1F600}"), "JS compares code units: 0xFF5E > 0xD83D");
    assert!(s("B") < s("a"));
}
