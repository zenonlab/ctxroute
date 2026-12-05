//! What the doctor says, as it says it: `say` (the success channel, silent under `--quiet`),
//! `log` (always), `check` (a verdict line, and its detail kept for the final scream).
//! WARNING: every line is written AT ONCE, never buffered to the end: a test (and a human)
//! synchronises on the "waiting for a real filesystem signal" line while the doctor waits.
//! WARNING: `--quiet` reduces ONLY the success output; a failed check always prints.

use std::io::Write;

pub struct Out {
    pub quiet: bool,
    pub checks: Vec<bool>,
    pub problems: Vec<String>,
}

impl Out {
    pub fn new(quiet: bool) -> Out {
        Out { quiet, checks: Vec::new(), problems: Vec::new() }
    }

    /// `console.log(msg)`.
    pub fn log(&self, msg: &str) {
        let mut o = std::io::stdout().lock();
        let _ = o.write_all(format!("{msg}\n").as_bytes());
        let _ = o.flush();
    }

    /// `console.error(msg)`.
    pub fn err(&self, msg: &str) {
        let _ = std::io::stderr().lock().write_all(format!("{msg}\n").as_bytes());
    }

    /// `say(msg)`: the success channel.
    pub fn say(&self, msg: &str) {
        if !self.quiet {
            self.log(msg);
        }
    }

    /// `check(name, cond, detail)`: the problem kept is `detail || name`.
    pub fn check(&mut self, name: &str, ok: bool, detail: &str) {
        self.checks.push(ok);
        if ok {
            self.say(&format!("  \u{2713} {name}"));
        } else {
            self.log(&format!("  \u{2717} {name}"));
            self.problems.push(if detail.is_empty() { name } else { detail }.to_string());
        }
    }
}
