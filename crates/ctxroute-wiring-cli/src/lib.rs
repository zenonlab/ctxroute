//! The guarded writers of the framework, each a port of one Node entry point with the same
//! arguments, the same output and the same exit codes:
//! - `render-units` = `service/render-units.js` (pure part: `service/render-units-pure.js`),
//! - `declare-http-address` = `service/declare-http-address.js`,
//! - `wiring-generate` = `tools/wiring-generate.js` (its command lane spawns this binary).
//! And the three facts the service installers and proofs read from the binary instead of
//! `node` (`service.rs`, no Node file of their own):
//! - `service-facts <host|port|lifecycle>` = `paths.httpEndpoint()` and
//!   `lifecycle-pure.resolveMode(paths.httpLifecycle())` as the installers ran them with `node -p`,
//! - `check-json <file>` = the `JSON.parse` of a daemon answer in `verify-*.sh`,
//! - `free-port` = the port a `net` server bound on 0 got, in `verify-window.sh`.
//! A tool appends what it prints to `stdout`/`stderr` and returns `Err(reason)` for a refusal;
//! `dispatch` prefixes the reason the way that tool's Node file does (`ctxroute REFUSED: ` for
//! the two service writers, `wiring-generate: ` for the generator) and `main` leaves with exit 2.

#![forbid(unsafe_code)]

pub mod address;
pub mod cli;
pub mod fsmsg;
pub mod generate;
pub mod service;
pub mod splice_write;
pub mod units;
pub mod units_pure;
pub use cli::cli;

use ctxroute_paths::runtime::Host;

/// The tool names, as typed after the binary.
pub const TOOLS: [&str; 6] = ["render-units", "declare-http-address", "wiring-generate", "service-facts", "check-json", "free-port"];

/// Runs one tool; `Err` carries the refusal line already prefixed, without its newline.
pub fn dispatch(h: &Host, name: &str, args: &[String], stdout: &mut String, stderr: &mut String) -> Result<(), String> {
    match name {
        "render-units" => units::run(h, args, stdout).map_err(|e| format!("ctxroute REFUSED: {e}")),
        "declare-http-address" => address::run(h, args, stdout).map_err(|e| format!("ctxroute REFUSED: {e}")),
        "wiring-generate" => generate::run(h, args, stdout, stderr).map_err(|e| format!("wiring-generate: {e}")),
        "service-facts" => service::facts(h, args, stdout).map_err(|e| format!("ctxroute REFUSED: {e}")),
        "check-json" => service::check_json(args, stdout).map_err(|e| format!("ctxroute REFUSED: {e}")),
        "free-port" => service::free_port(stdout).map_err(|e| format!("ctxroute REFUSED: {e}")),
        _ => Err(format!("ctxroute REFUSED: unknown tool {name:?}; expected one of: {}", TOOLS.join(", "))),
    }
}
