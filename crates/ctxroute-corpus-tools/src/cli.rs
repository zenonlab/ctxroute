//! `ctxroute corpus-tools <tool> [args]`: one corpus tool as a process.

use std::io::Write;

/// Runs the tool named by `args[0]` with the rest of `args`, then leaves the process.
pub fn cli(args: &[String]) {
    let name = args.first().cloned().unwrap_or_default();
    let rest = args.get(1..).unwrap_or(&[]);
    let out = match ctxroute_paths::runtime::Host::system() {
        Ok(h) => crate::dispatch(&h, &name, rest),
        Err(refusal) => crate::out::Out { stdout: String::new(), stderr: format!("{refusal}\n"), code: 2 },
    };
    let _ = std::io::stdout().lock().write_all(out.stdout.as_bytes());
    let _ = std::io::stderr().lock().write_all(out.stderr.as_bytes());
    ctxroute_shell::exit_after_flush(out.code);
}
