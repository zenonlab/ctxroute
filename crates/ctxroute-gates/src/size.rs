//! G1: files and crates stay small (fast compilation, one idea per crate) and crates are not
//! crumbled either (each crate has a fixed cost).
//! WARNING: These ceilings only go DOWN. A file over its ceiling is split, never exempted.
//! A crate is what rustc compiles as ONE unit: a package's library and binaries together, while
//! each file directly under `tests/` is a crate of its own (the Cargo book, "Cargo Targets",
//! integration tests: "Each file in tests/ is compiled as a separate crate"). Such a file keeps
//! every FILE ceiling; it is never summed into the package's crate count (decision D95: the
//! process tests of the one binary all live in its package, where they cannot be split off).

use crate::lexer::scan;
use crate::report::Report;
use crate::workspace::CrateSrc;

pub const FILE_CODE_MAX: usize = 300;
pub const FILE_TOTAL_MAX: usize = 500;
pub const CRATE_CODE_MAX: usize = 2000;
pub const CRATE_CODE_MIN: usize = 30;

/// `crates/<c>/tests/<name>.rs`: an integration test, compiled as its own crate. A module below
/// `tests/` (`tests/common/mod.rs`) belongs to every test that includes it and stays counted.
pub fn own_test_crate(rel: &str) -> bool {
    let parts: Vec<&str> = rel.split(['/', '\\']).collect();
    parts.len() >= 2 && parts[parts.len() - 2] == "tests" && rel.ends_with(".rs")
}

pub fn check(crates: &[CrateSrc]) -> Report {
    let mut r = Report::new("G1 size", "file(s)");
    for c in crates {
        let mut crate_code = 0;
        for f in &c.files {
            r.examined += 1;
            let s = scan(&f.text);
            if !own_test_crate(&f.rel) {
                crate_code += s.code_lines;
            }
            if s.code_lines > FILE_CODE_MAX {
                r.violations.push(format!("{}: {} code lines > {FILE_CODE_MAX}", f.rel, s.code_lines));
            }
            if s.total_lines > FILE_TOTAL_MAX {
                r.violations.push(format!("{}: {} lines > {FILE_TOTAL_MAX}", f.rel, s.total_lines));
            }
        }
        if crate_code > CRATE_CODE_MAX {
            r.violations.push(format!("crate {}: {crate_code} code lines > {CRATE_CODE_MAX}: split it", c.name));
        }
        // The floor fights crumbled LIBRARIES; a package with no library is a shipped binary's
        // entry (D61: one dispatch), which nothing can absorb.
        let library = c.files.iter().any(|f| f.rel.replace('\\', "/").ends_with("/src/lib.rs"));
        if library && crate_code < CRATE_CODE_MIN {
            r.violations.push(format!("crate {}: {crate_code} code lines < {CRATE_CODE_MIN}: merge it", c.name));
        }
    }
    r
}
