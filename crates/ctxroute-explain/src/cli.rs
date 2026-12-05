//! `ctxroute explain [args]`: the explain tool as a process.

use std::io::Write;

/// Runs explain with Node's arguments, then leaves the process.
pub fn cli(args: &[String]) {
    let cwd = std::env::current_dir().map(|p| p.to_string_lossy().into_owned()).unwrap_or_default();
    let out = match ctxroute_paths::runtime::Host::system() {
        Ok(h) => crate::run(&h, args, cwd),
        Err(refusal) => crate::Run { stdout: String::new(), stderr: format!("{refusal}\n"), code: 2 },
    };
    let _ = std::io::stdout().lock().write_all(out.stdout.as_bytes());
    let _ = std::io::stderr().lock().write_all(out.stderr.as_bytes());
    ctxroute_shell::exit_after_flush(out.code);
}
