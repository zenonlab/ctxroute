//! The fleet-corpus tools (ports of `tools/check-collisions.js`, `tools/lint-corpus.js`,
//! `tools/scope-reach.js`, `tools/language-doc.js`): each reads the corpus through the same
//! reader and loader as the engine, decides through the pure crates, and returns its two streams
//! and exit code; `main` prints them.

#![forbid(unsafe_code)]

pub mod cli;
pub mod collisions;
pub mod fleet_read;
pub mod language;
pub mod lint;
pub mod out;
pub mod reach;
pub use cli::cli;

use ctxroute_paths::runtime::Host;

/// The tools this binary answers to, by the Node file's name.
pub const TOOLS: [&str; 4] = ["check-collisions", "lint-corpus", "scope-reach", "language-doc"];

/// Runs one tool; an unknown name is a named refusal (exit 2).
pub fn dispatch(h: &Host, name: &str, args: &[String]) -> out::Out {
    match name {
        "check-collisions" => collisions::run(h, args),
        "lint-corpus" => lint::run(h, args),
        "scope-reach" => reach::run(h, args),
        "language-doc" => language::run(h, args),
        _ => {
            let mut o = out::Out::default();
            o.err(&format!("ctxroute-corpus-tools: unknown tool {name:?}; known: {}", TOOLS.join(", ")));
            o.code = 2;
            o
        }
    }
}
