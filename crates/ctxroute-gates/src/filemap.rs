//! G14: every file of the tree has its line in FILE-MAP.md, and every line names a file that
//! exists. An entry is a list item starting with the path in backticks: "- `path`: role".

use crate::report::Report;
use std::collections::HashSet;

pub fn check(tracked: &[String], file_map: Option<&str>) -> Report {
    let mut r = Report::new("G14 file map", "file(s)");
    let Some(map) = file_map else {
        r.violations.push("FILE-MAP.md is missing".to_string());
        return r;
    };
    // Sets, never a list scanned per file: the check stays linear at any tree size.
    let entries: Vec<&str> = map
        .lines()
        .filter_map(|l| l.strip_prefix("- `")?.split('`').next())
        .collect();
    let mapped: HashSet<&str> = entries.iter().copied().collect();
    let present: HashSet<&str> = tracked.iter().map(String::as_str).collect();
    for file in tracked {
        r.examined += 1;
        if !mapped.contains(file.as_str()) {
            r.violations.push(format!("{file}: no line in FILE-MAP.md"));
        }
    }
    for entry in &entries {
        if !present.contains(entry) {
            r.violations.push(format!("FILE-MAP.md names {entry}, which is not in the tree"));
        }
    }
    r
}
