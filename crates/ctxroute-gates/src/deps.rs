//! G2: zero external crates (decision D1): every package of Cargo.lock is a workspace member.
//! G3: zero procedural macros (they are the slowest thing to compile and run).

use crate::report::Report;
use crate::workspace::CrateSrc;

pub fn check_lock(lock: Option<&str>, crates: &[CrateSrc]) -> Report {
    let mut r = Report::new("G2 dependencies", "lock package(s)");
    let Some(lock) = lock else {
        r.violations.push("Cargo.lock is missing: build once and track it".to_string());
        return r;
    };
    for block in lock.split("[[package]]").skip(1) {
        r.examined += 1;
        let name = field(block, "name").unwrap_or_default();
        if let Some(source) = field(block, "source") {
            r.violations.push(format!("package {name} comes from {source}: no external crate (D1)"));
        } else if !crates.iter().any(|c| c.name == name) {
            r.violations.push(format!("package {name} is not a workspace member"));
        }
    }
    r
}

/// G19: every library declares `doctest = false`. No crate here writes a documentation test, so
/// rustdoc's pass per library is empty work on every test run (measured on another workspace:
/// 42 empty passes, 21.9 s down to 12.9 s). A crate that one day writes doc tests removes the line
/// on purpose, and this gate says so.
pub fn check_doctest(crates: &[CrateSrc]) -> Report {
    let mut r = Report::new("G19 no empty doc-test pass", "library crate(s)");
    for c in crates.iter().filter(|c| c.files.iter().any(|f| f.rel.ends_with("/src/lib.rs"))) {
        r.examined += 1;
        let declared = c.manifest.lines().any(|l| l.split('#').next().unwrap_or("").replace(' ', "") == "doctest=false");
        if !declared {
            r.violations.push(format!("crate {} has a library without `doctest = false` under [lib]: an empty rustdoc pass per test run", c.name));
        }
    }
    r
}

pub fn check_proc_macro(crates: &[CrateSrc]) -> Report {
    let mut r = Report::new("G3 no proc macro", "manifest(s)");
    for c in crates {
        r.examined += 1;
        let declares = c.manifest.lines().any(|l| {
            let code = l.split('#').next().unwrap_or("").trim();
            code.starts_with("proc-macro") || code.starts_with("proc_macro")
        });
        if declares {
            r.violations.push(format!("crate {} declares a procedural macro", c.name));
        }
    }
    r
}

fn field(block: &str, key: &str) -> Option<String> {
    block.lines().find_map(|l| {
        let rest = l.trim().strip_prefix(key)?.trim_start().strip_prefix('=')?;
        Some(rest.trim().trim_matches('"').to_string())
    })
}
