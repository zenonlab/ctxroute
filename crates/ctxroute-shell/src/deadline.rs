//! The process deadline of a hook (port of `src/deadline.js`): armed BEFORE any I/O, it ends the
//! process with exit 0 when the work outlives it, after a best-effort `on_expire`.
//! WHY: Claude Code on Windows does not always send EOF on stdin (anthropics/claude-code#68626),
//! and a hook waiting for an end that never comes is a zombie: 875 live processes measured on
//! 2026-07-15. WARNING: 30 s, NEVER lowered without a measurement UNDER LOAD; 2 s silenced 19 of
//! 24 hooks before they injected. A deadline bounds the infinite, it optimises nothing.
//! WARNING: exit 0 ALWAYS (a non-zero hook may read as a refusal), and an `on_expire` that panics
//! still exits: an emergency output that can fail is not an output.
//! Node unrefs its timer so it never holds the loop; a Rust process ends when `main` returns
//! whatever a detached thread is doing, so the waiting thread holds nothing either. Unlike Node,
//! this thread DOES interrupt a synchronous operation of the main thread (Node's accepted limit).

use std::sync::mpsc;
use std::time::Duration;

pub const DEFAULT_MS: f64 = 30_000.0;
/// Node's `TIMEOUT_MAX` (2^31 - 1): a longer or non-positive delay fires after 1 ms.
const TIMEOUT_MAX: f64 = 2_147_483_647.0;

/// The delay Node's `arm` resolves: a finite `ms` wins, else a positive finite
/// `CTXROUTE_DEADLINE_MS` read by `Number()`, else the default; then `setTimeout`'s clamp.
pub fn resolve_ms(ms: Option<f64>, env: Option<&str>) -> f64 {
    let env_ms = env.map_or(f64::NAN, |v| ctxroute_jsops::to_number(&ctxroute_jsvalue::JsValue::from(v)));
    let chosen = match ms {
        Some(m) if m.is_finite() => m,
        _ if env_ms.is_finite() && env_ms > 0.0 => env_ms,
        _ => DEFAULT_MS,
    };
    if (1.0..=TIMEOUT_MAX).contains(&chosen) { chosen } else { 1.0 }
}

/// Disarms on drop or `disarm()` (tests only; never in production).
pub struct Disarm(Option<mpsc::Sender<()>>);

impl Disarm {
    pub fn disarm(mut self) {
        self.0.take();
    }
}

impl Drop for Disarm {
    fn drop(&mut self) {
        if let Some(tx) = self.0.take() {
            let _ = tx.send(());
        }
    }
}

/// Arms the deadline. Keep the returned guard alive for the life of the process (dropping it
/// disarms, as Node's `disarm()`).
pub fn arm(ms: Option<f64>, on_expire: Option<Box<dyn FnOnce() + Send>>) -> Disarm {
    let env = std::env::var("CTXROUTE_DEADLINE_MS").ok();
    let delay = Duration::from_secs_f64(resolve_ms(ms, env.as_deref()) / 1000.0);
    let (tx, rx) = mpsc::channel::<()>();
    std::thread::spawn(move || {
        if let Err(mpsc::RecvTimeoutError::Timeout) = rx.recv_timeout(delay) {
            if let Some(f) = on_expire {
                let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f));
            }
            std::process::exit(0);
        }
    });
    Disarm(Some(tx))
}
