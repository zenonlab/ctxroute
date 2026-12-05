//! `ctxroute wiring <tool> [args]`: one wiring tool as a process.

use std::io::Write;

/// Runs the tool named by `args[0]` with the rest of `args`, then leaves the process.
pub fn cli(args: &[String]) {
    let name = args.first().cloned().unwrap_or_default();
    let rest = args.get(1..).unwrap_or(&[]);
    let (mut stdout, mut stderr) = (String::new(), String::new());
    let verdict = match ctxroute_paths::runtime::Host::system() {
        Ok(h) => crate::dispatch(&h, &name, rest, &mut stdout, &mut stderr),
        Err(refusal) => Err(refusal),
    };
    let code = match verdict {
        Ok(()) => 0,
        Err(line) => {
            stderr.push_str(&line);
            stderr.push('\n');
            2
        }
    };
    let _ = std::io::stdout().lock().write_all(stdout.as_bytes());
    let _ = std::io::stderr().lock().write_all(stderr.as_bytes());
    ctxroute_shell::exit_after_flush(code);
}
