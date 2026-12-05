//! Port of `createEventWaiter` (tools/doctor.js) and of the read it serves: a wiring file that is
//! not there YET (a rename window) is waited for on a REAL kernel signal (a watch on its parent
//! directory), with an exponential-backoff, full-jitter fallback tick in case one event is missed,
//! bounded by a generous ceiling (motive `undecidable`: whether the file will ever come back).
//! WARNING: never a fixed delay sized to one measurement (the 2026-09-14 defect). The ceiling only
//! needs to be LARGE; `CTXROUTE_TEST_CEILING_MS` shortens it for a test's own process only.
//! WARNING: the wait announces itself ONCE on the success channel: a test synchronises on that
//! real observation of the child instead of racing its startup (2026-09-19).

use ctxroute_doctor_model::notice::{ReadFailure, read_settings_through};
use ctxroute_jsvalue::JsValue;
use ctxroute_paths::runtime::Host;
use ctxroute_sys::watch::DirWatch;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use crate::out::Out;

/// `Number(process.env.CTXROUTE_TEST_CEILING_MS) || 120000`.
pub fn ceiling_ms(h: &Host) -> f64 {
    let raw = (h.env)("CTXROUTE_TEST_CEILING_MS").map_or(JsValue::Undefined, |v| JsValue::from(v.as_str()));
    let n = ctxroute_jsops::to_number(&raw);
    if n == 0.0 || n.is_nan() { 120_000.0 } else { n }
}

struct Waiter<'a> {
    path: &'a str,
    started: Instant,
    ceiling_ms: f64,
    attempt: i32,
    watch: Option<DirWatch>,
    announced: bool,
    seed: u64,
}

impl Waiter<'_> {
    /// `Math.random()`: a xorshift seeded from the clock and the pid (only spacing concurrent
    /// doctors apart; never a verdict).
    fn random(&mut self) -> f64 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 7;
        self.seed ^= self.seed << 17;
        (self.seed >> 11) as f64 / (1u64 << 53) as f64
    }

    fn elapsed_ms(&self) -> f64 {
        self.started.elapsed().as_secs_f64() * 1000.0
    }

    fn next_signal(&mut self, out: &Out) {
        if !self.announced {
            self.announced = true;
            out.say(&format!("  \u{2026} waiting for a real filesystem signal on {}", self.path));
        }
        self.attempt += 1;
        let doubling = (25.0 * 2f64.powi(self.attempt)).min(1000.0);
        let jitter = self.random() * doubling;
        let remaining = self.ceiling_ms - self.elapsed_ms();
        let tick = jitter.min(remaining).max(0.0) as u32;
        let woke = self.watch.as_mut().map(|w| w.wait_for(tick));
        if !matches!(woke, Some(Ok(_))) {
            std::thread::sleep(Duration::from_millis(u64::from(tick)));
        }
    }
}

/// `fs.readFileSync(p, 'utf8')` with Node's error `code` and `message`.
fn read(p: &str) -> Result<String, ReadFailure> {
    ctxroute_wiring_cli::fsmsg::read_text(p).map_err(|message| ReadFailure {
        code: message.split(':').next().map(str::to_string),
        name: Some("Error".into()),
        message,
    })
}

/// `readSettingsThrough(read, path, waiter.nextSignal, waiter.giveUp)`: `Ok(raw)` or the detail.
pub fn read_through(h: &Host, out: &Out, path: &str) -> Result<String, String> {
    let dir = std::path::Path::new(path).parent().filter(|d| !d.as_os_str().is_empty()).unwrap_or(std::path::Path::new("."));
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).map_or(1, |d| d.as_nanos() as u64);
    let w = std::cell::RefCell::new(Waiter {
        path,
        started: Instant::now(),
        ceiling_ms: ceiling_ms(h),
        attempt: 0,
        watch: DirWatch::new(dir).ok(),
        announced: false,
        seed: (nanos ^ u64::from(std::process::id()).rotate_left(32)) | 1,
    });
    let got = read_settings_through(&mut |p| read(p), path, &mut || w.borrow_mut().next_signal(out), &mut || {
        let w = w.borrow();
        w.elapsed_ms() >= w.ceiling_ms
    });
    match got.field("raw").as_str() {
        Some(raw) => Ok(raw.to_utf8_lossy()),
        None => Err(ctxroute_jsops::to_js_string(got.field("detail")).to_utf8_lossy()),
    }
}
