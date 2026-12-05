//! The guard of the helpers' door: a test file of this crate never defines again what
//! `tests/common` provides, and never a teardown (`impl Drop`) of its own. The names are DERIVED
//! from `common/mod.rs` (every `pub fn` and `pub struct`), so a helper added to the door is
//! guarded by itself; a copy found is named with its file.

fn defined(text: &str, keyword: &str) -> Vec<String> {
    text.lines()
        .filter_map(|l| l.strip_prefix(keyword))
        .filter_map(|rest| rest.split(['(', '<', ' ', '{']).next())
        .filter(|n| !n.is_empty())
        .map(str::to_string)
        .collect()
}

#[test]
fn test_helpers_live_behind_the_door() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests");
    let door = std::fs::read_to_string(dir.join("common").join("mod.rs")).unwrap();
    let mut names = defined(&door, "pub fn ");
    names.extend(defined(&door, "pub struct "));
    assert!(names.len() >= 12, "assert: anti-vacuity: the door names only {names:?}");
    let mut files = 0;
    let mut copies = Vec::new();
    for e in ctxroute_sys::dir::read_dir(&dir).unwrap().flatten() {
        let path = e.path();
        if path.extension().is_none_or(|x| x != "rs") {
            continue;
        }
        files += 1;
        let text = std::fs::read_to_string(&path).unwrap();
        let file = path.file_name().unwrap().to_string_lossy().into_owned();
        for own in defined(&text, "fn ").into_iter().chain(defined(&text, "struct ")) {
            if names.contains(&own) {
                copies.push(format!("{file}: {own}"));
            }
        }
        if text.lines().any(|l| l.trim_start().starts_with("impl Drop for")) {
            copies.push(format!("{file}: impl Drop (use common::Tree or common::Twins)"));
        }
    }
    assert!(files >= 18, "assert: anti-vacuity: only {files} test file(s) read");
    assert!(copies.is_empty(), "assert: helpers defined outside tests/common: {copies:?}");
}
