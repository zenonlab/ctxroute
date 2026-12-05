//! `ctxroute daemon`: starts every lane, then this thread waits for ever (the process ends
//! through the engine, which flushes the memory first).
//! WARNING: a refusal at start ends the process with exit 1, as Node's uncaught throw does.

/// Runs the daemon; never returns while it serves.
pub fn cli() {
    match crate::start() {
        Ok(()) => loop {
            std::thread::park();
        },
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(1);
        }
    }
}
