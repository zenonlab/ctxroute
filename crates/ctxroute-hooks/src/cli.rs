//! `ctxroute hook <name> [args]`: one hook shell as a process (the Node `node <shell>.js`).
//! WARNING: the shell is chosen from the arguments (no I/O), then its OWN deadline is armed
//! before any I/O; every path ends through the flushed exits of `ctxroute-shell`.

use ctxroute_journal::{ErrorInfo, Writer};
use ctxroute_jsvalue::JsValue;
use ctxroute_paths::runtime::Host;

use crate::shells::{Input, SHELLS};

/// Runs the hook named `name` and leaves the process.
pub fn run(name: &str) {
    let Some(shell) = SHELLS.iter().find(|s| s.name == name) else {
        let known: Vec<&str> = SHELLS.iter().map(|s| s.name).collect();
        eprintln!("ctxroute hook: unknown hook {name:?}; known: {}", known.join(", "));
        ctxroute_shell::exit_after_flush(2);
        return;
    };
    let _deadline = ctxroute_shell::deadline::arm(shell.deadline_ms, None);
    let Ok(h) = Host::system() else {
        ctxroute_shell::exit_after_flush(0);
        return;
    };
    let writer = Writer::new(&h, std::process::id());
    let data = match &shell.input {
        Input::Ignored => JsValue::Undefined,
        Input::Json(journals) => match ctxroute_shell::read_stdin_json() {
            Ok(data) => data,
            Err(error) => {
                if let Some(hook) = journals {
                    writer.hook_error(hook, &ErrorInfo { error, code: None, at: None });
                }
                ctxroute_shell::exit_after_flush(0);
                return;
            }
        },
    };
    if let Some(text) = (shell.run)(&h, &writer, &data) {
        ctxroute_shell::print_then_exit(&text);
    }
    ctxroute_shell::exit_unless_printing();
}
