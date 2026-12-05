//! The ONE closed table from a module a manifest may wire (its Node path, the manifest's own
//! vocabulary) to the words of the ONE shipped binary that run the same program:
//! `src/hooks/<x>.js` -> `hook <x>`, `tools/doctor.js` -> `doctor`,
//! `tools/lint-corpus.js` -> `corpus-tools lint-corpus`.
//! WARNING: CLOSED ON PURPOSE. A module outside this table is a NAMED REFUSAL, never a guess
//! derived from its file name: a guessed program is a declaration that RUNS, exits with an
//! unknown-program refusal on every event, and wires nothing, with no error the agent ever sees.
//! WARNING: this table is the ONLY copy. The plan reads it to emit a command, and the process
//! differential reads it to normalise Node's `node <root>/<module>` into `<binary> <words>`;
//! a second copy anywhere would be the drift this file exists to prevent.

/// `(module, words)`: the eleven modules of the oracle's `wiring.json`, sorted by module.
pub const MODULE_WORDS: [(&str, &str); 11] = [
    ("src/hooks/canary-check.js", "hook canary-check"),
    ("src/hooks/ctxroute-reset.js", "hook ctxroute-reset"),
    ("src/hooks/daemon-ensure.js", "hook daemon-ensure"),
    ("src/hooks/doc-inject.js", "hook doc-inject"),
    ("src/hooks/doc-write-guard.js", "hook doc-write-guard"),
    ("src/hooks/session-inject.js", "hook session-inject"),
    ("src/hooks/turn-count.js", "hook turn-count"),
    ("src/hooks/wrap-up-stop.js", "hook wrap-up-stop"),
    ("src/hooks/wrap-up-touch.js", "hook wrap-up-touch"),
    ("tools/doctor.js", "doctor"),
    ("tools/lint-corpus.js", "corpus-tools lint-corpus"),
];

/// The binary's words for `module`, or the named refusal.
pub fn words_of(module: &str) -> Result<&'static str, String> {
    MODULE_WORDS.iter().find(|(m, _)| *m == module).map(|(_, w)| *w).ok_or_else(|| {
        let known: Vec<&str> = MODULE_WORDS.iter().map(|(m, _)| *m).collect();
        format!(
            "wiring.json: `{module}` has no program in the shipped binary \u{2014} the modules a manifest may wire are: {}. A module outside this table is refused, never guessed from its file name: a guessed program is a declaration that runs and wires nothing",
            known.join(", ")
        )
    })
}

/// The program path a command may start with: non-empty and free of whitespace, because the
/// harness hands the command to a shell that splits on whitespace (an unquoted path with a space
/// runs a program that does not exist, on every event, in silence).
pub fn check_program(program: &str) -> Result<(), String> {
    if program.is_empty() || program.chars().any(char::is_whitespace) {
        return Err(format!(
            "wiring.json: the binary path {program:?} is empty or contains whitespace \u{2014} the harness runs a command through a shell that splits on whitespace, so that path would run a program that does not exist. Install the binary under a path without spaces"
        ));
    }
    Ok(())
}
