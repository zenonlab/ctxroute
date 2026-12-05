//! The hooks the doctor expects in a wiring (the `HOOKS` and `GATE` tables of
//! `src/doctor-wiring-pure.js`): each one's file, how its declaration is recognised, whether its
//! path is checked, and the sentences said when it is missing, dead or another copy.

pub const GATE_FILE: &str = "doc-inject.js";

pub struct Hook {
    pub base: &'static str,
    /// Substrings any of which recognises the declaration (`/canar[yi]-check/` = two).
    pub marks: &'static [&'static str],
    pub file: bool,
    pub label: &'static str,
    pub name: &'static str,
    pub detail: &'static str,
    /// `absent(file)` and `copy(file, repo)` templates: `{f}` and `{repo}` are filled in.
    pub absent: &'static str,
    pub copy: &'static str,
}

pub const RESET: usize = 0;
pub const SESSION: usize = 1;

pub const HOOKS: [Hook; 5] = [
    Hook {
        base: "ctxroute-reset.js",
        marks: &["ctxroute-reset"],
        file: true,
        label: "file",
        name: "the PreCompact reset is wired (ctxroute-reset.js)",
        detail: "ctxroute-reset.js missing from settings.json: no more re-injection after compaction, in silence.",
        absent: "settings.json points at a NON-EXISTENT file: {f} \u{2014} hook dead in silence.",
        copy: "settings.json points at ANOTHER copy of the framework: {f} (this repo: {repo}) \u{2014} your changes here do not apply.",
    },
    Hook {
        base: "session-inject.js",
        marks: &["session-inject"],
        file: true,
        label: "SESSION gate",
        name: "the SESSION gate (session-inject.js) is wired on SessionStart",
        detail: "session-inject.js missing from settings.json: no docs/session/ doc injected any more, in silence.",
        absent: "settings.json points at a non-existent session gate: {f} \u{2014} hook dead in silence.",
        copy: "settings.json points at ANOTHER copy of the session gate: {f} (this repo: {repo}).",
    },
    Hook {
        base: "doc-write-guard.js",
        marks: &["doc-write-guard"],
        file: false,
        label: "file",
        name: "the write guard (doc-write-guard.js) is wired on PostToolUse",
        detail: "doc-write-guard.js missing from settings.json: no more real-time feedback on an invalid doc.",
        absent: "",
        copy: "",
    },
    Hook {
        base: "turn-count.js",
        marks: &["turn-count"],
        file: false,
        label: "file",
        name: "the TURN gate (turn-count.js) is wired on UserPromptSubmit",
        detail: "turn-count.js missing from settings.json: driftUnit turn dead \u{2014} docs never re-injected, in silence.",
        absent: "",
        copy: "",
    },
    Hook {
        base: "canary-check.js",
        marks: &["canary-check", "canari-check"],
        file: true,
        label: "file",
        name: "the CANARY (canary-check.js) is wired on UserPromptSubmit",
        detail: "canary-check.js missing from settings.json: NO witness checks any more that the harness still consumes our injections. The day it stops, everything stays green and nothing reaches the agent any more.",
        absent: "settings.json points at a NON-EXISTENT file: {f} \u{2014} the witness died before serving.",
        copy: "settings.json points at ANOTHER copy of the framework: {f} (this repo: {repo}).",
    },
];

pub const GATE: Hook = Hook {
    base: GATE_FILE,
    marks: &[],
    file: true,
    label: "GATE",
    name: "",
    detail: "",
    absent: "settings.json points at a NON-EXISTENT GATE: {f} \u{2014} hook dead in silence.",
    copy: "settings.json points at ANOTHER copy of the gate: {f} (this repo: {repo}).",
};

impl Hook {
    /// The template with each placeholder filled ONCE, in order, by splitting: a value that
    /// itself contains a placeholder is never filled again.
    fn fill(template: &str, values: &[(&str, &str)]) -> String {
        let mut out = String::new();
        let mut rest = template;
        for (mark, value) in values {
            let Some((head, tail)) = rest.split_once(mark) else { break };
            out.push_str(head);
            out.push_str(value);
            rest = tail;
        }
        out.push_str(rest);
        out
    }

    pub fn absent_of(&self, file: &str) -> String {
        Self::fill(self.absent, &[("{f}", file)])
    }

    pub fn copy_of(&self, file: &str, repo: &str) -> String {
        Self::fill(self.copy, &[("{f}", file), ("{repo}", repo)])
    }
}