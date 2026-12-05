//! G7: `unsafe` and `extern` live only in the system crate; every other crate root forbids
//! unsafe code.
//! G11: the process exits only through the flushed exit of the shell crate (plus the daemon's
//! declared immediate exit 90), so no output is ever lost to an early exit.

use crate::lexer::{scan, word_lines};
use crate::report::Report;
use crate::workspace::CrateSrc;

/// The only crate allowed to hold `unsafe` and `extern`.
pub const SYSTEM_CRATE: &str = "ctxroute-sys";

/// Crates allowed to call `std::process::exit`, each with its declared reason.
pub const EXIT_ALLOWED: &[(&str, &str)] = &[
    ("ctxroute-shell", "the one flushed exit of every hook process"),
    ("ctxroute-daemon", "immediate exit 90 when its own code changed (supervisor contract)"),
];

const FORBID_ATTR: &str = "#![forbid(unsafe_code)]";

pub fn check_unsafe(crates: &[CrateSrc]) -> Report {
    let mut r = Report::new("G7 unsafe confined", "file(s)");
    for c in crates.iter().filter(|c| c.name != SYSTEM_CRATE) {
        for f in &c.files {
            r.examined += 1;
            let code = scan(&f.text).code;
            for word in ["unsafe", "extern"] {
                for line in word_lines(&code, word) {
                    r.violations.push(format!("{}:{line}: `{word}` outside {SYSTEM_CRATE}", f.rel));
                }
            }
            let is_root = f.rel.ends_with("/src/lib.rs") || f.rel.ends_with("/src/main.rs");
            if is_root && !code.contains(FORBID_ATTR) {
                r.violations.push(format!("{}: crate root without {FORBID_ATTR}", f.rel));
            }
        }
    }
    r
}

pub fn check_exit(crates: &[CrateSrc]) -> Report {
    let mut r = Report::new("G11 flushed exit", "file(s)");
    for c in crates.iter().filter(|c| !EXIT_ALLOWED.iter().any(|(name, _)| *name == c.name)) {
        for f in &c.files {
            r.examined += 1;
            let code = scan(&f.text).code;
            for (n, line) in code.lines().enumerate() {
                let imports = line.trim_start().starts_with("use") && line.contains("process");
                let calls = line.contains("process::exit");
                if calls || (imports && !word_lines(line, "exit").is_empty()) {
                    r.violations.push(format!("{}:{}: process exit outside the shell crate", f.rel, n + 1));
                }
            }
        }
    }
    r
}
