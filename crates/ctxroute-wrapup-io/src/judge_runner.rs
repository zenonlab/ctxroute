//! Port of `src/judge-runner.js`: runs the adopter's judges for the `wrapUp` option. A judge is
//! ANY command, given as an argument vector and started WITHOUT a shell, in the session's cwd,
//! with the versioned contract as JSON on stdin; all judges run IN PARALLEL.
//! WARNING: THE BOUND KILLS THE WHOLE TREE (a judge may start processes of its own): Windows
//! `taskkill -pid <pid> -t -f` while the root lives, POSIX the judge's own process group. A
//! plain kill of the root leaves an orphan holding the pipes, and the run never returns.
//! WARNING: THE BOUND ANSWERS AT ONCE, it never waits for the pipes to close: an orphan can keep
//! them open for ever. What was read so far is the output.
//! WARNING: each stream is capped at MAX_STREAM_BYTES and the cut is SAID: a cut that is not
//! announced reads as a complete report.
//! WARNING: it never fails: a judge that cannot start is a `spawnError`, read as `broken`.

use std::io::{Read, Write};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use ctxroute_jsops::prop;
use ctxroute_jsvalue::{JsValue, object, quote};

pub const MAX_STREAM_BYTES: usize = 1024 * 1024;

/// One stream's bytes, capped, with the count of what was not kept.
#[derive(Default)]
struct Collector {
    kept: Vec<u8>,
    dropped: usize,
}

impl Collector {
    fn push(&mut self, buf: &[u8]) {
        let room = MAX_STREAM_BYTES.saturating_sub(self.kept.len());
        let part = buf.len().min(room);
        self.kept.extend_from_slice(&buf[..part]);
        self.dropped += buf.len() - part;
    }

    fn text(&self) -> String {
        let t = String::from_utf8_lossy(&self.kept).into_owned();
        if self.dropped > 0 { format!("{t}\n[\u{2026} {} more bytes not kept]", self.dropped) } else { t }
    }
}

enum Event {
    Exit(Option<i32>),
    StreamClosed,
}

fn kill_tree(pid: u32) {
    let pid = pid.to_string();
    let _ = if cfg!(windows) {
        Command::new("taskkill").args(["-pid", &pid, "-t", "-f"]).stdout(Stdio::null()).stderr(Stdio::null()).status()
    } else {
        Command::new("kill").args(["-KILL", &format!("-{pid}")]).stdout(Stdio::null()).stderr(Stdio::null()).status()
    };
}

fn spawn(command: &[String], cwd: &str) -> std::io::Result<Child> {
    let mut cmd = Command::new(&command[0]);
    cmd.args(&command[1..]).current_dir(cwd).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
    #[cfg(windows)]
    std::os::windows::process::CommandExt::creation_flags(&mut cmd, 0x0800_0000);
    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(&mut cmd, 0);
    cmd.spawn()
}

fn pump(mut stream: impl Read + Send + 'static, into: Arc<Mutex<Collector>>, done: mpsc::Sender<Event>) {
    std::thread::spawn(move || {
        let mut buf = [0u8; 64 * 1024];
        while let Ok(n) = stream.read(&mut buf) {
            if n == 0 {
                break;
            }
            if let Ok(mut c) = into.lock() {
                c.push(&buf[..n]);
            }
        }
        let _ = done.send(Event::StreamClosed);
    });
}

fn result(name: &JsValue, exit: Option<i32>, out: &Arc<Mutex<Collector>>, err: &Arc<Mutex<Collector>>, timed_out: bool, spawn_error: Option<String>) -> JsValue {
    let text = |c: &Arc<Mutex<Collector>>| c.lock().map(|c| c.text()).unwrap_or_default();
    object(vec![
        ("name", name.clone()),
        ("exitCode", exit.map_or(JsValue::Null, |c| JsValue::Number(f64::from(c)))),
        ("stdout", JsValue::from(text(out).as_str())),
        ("stderr", JsValue::from(text(err).as_str())),
        ("timedOut", JsValue::Bool(timed_out)),
        ("spawnError", spawn_error.map_or(JsValue::Null, |e| JsValue::from(e.as_str()))),
    ])
}

/// `runJudge(judge, input, { cwd, timeoutMs })`: `{ name, exitCode, stdout, stderr, timedOut,
/// spawnError }`.
pub fn run_judge(judge: &JsValue, input: &JsValue, cwd: &str, timeout_ms: u64) -> JsValue {
    let name = prop(judge, &"name".into());
    let out = Arc::new(Mutex::new(Collector::default()));
    let err = Arc::new(Mutex::new(Collector::default()));
    let command: Vec<String> = prop(judge, &"command".into()).as_array().map(|a| a.iter().filter_map(|v| v.as_str().map(|s| s.to_utf8_lossy())).collect()).unwrap_or_default();
    if command.is_empty() {
        let e = "The \"file\" argument must be of type string. Received undefined".to_string();
        return result(&name, None, &out, &err, false, Some(e));
    }
    let mut child = match spawn(&command, cwd) {
        Ok(c) => c,
        Err(e) => {
            let code = ctxroute_journal::io_code(&e).unwrap_or_else(|| "UNKNOWN".into());
            return result(&name, None, &out, &err, false, Some(format!("spawn {} {code}", command[0])));
        }
    };
    // The bound starts once the judge is running, as Node's timer does.
    let deadline = Instant::now() + Duration::from_millis(timeout_ms);
    let (tx, rx) = mpsc::channel();
    if let Some(s) = child.stdout.take() {
        pump(s, out.clone(), tx.clone());
    }
    if let Some(s) = child.stderr.take() {
        pump(s, err.clone(), tx.clone());
    }
    if let Some(mut stdin) = child.stdin.take() {
        // A judge that never reads stdin closes it: the write error is not the judge's verdict.
        let _ = stdin.write_all(quote(input).as_bytes());
    }
    let pid = child.id();
    let exit_tx = tx;
    std::thread::spawn(move || {
        let code = child.wait().ok().and_then(|s| s.code());
        let _ = exit_tx.send(Event::Exit(code));
    });
    let (mut exit, mut exited, mut open) = (None, false, 2);
    while !(exited && open == 0) {
        match rx.recv_timeout(deadline.saturating_duration_since(Instant::now())) {
            Ok(Event::Exit(code)) => {
                exit = code;
                exited = true;
            }
            Ok(Event::StreamClosed) => open -= 1,
            Err(_) => {
                kill_tree(pid);
                return result(&name, None, &out, &err, true, None);
            }
        }
    }
    result(&name, exit, &out, &err, false, None)
}

/// `runJudges(judges, input, opts)` for per-judge inputs: every judge in parallel, results in
/// the judges' order.
pub fn run_judges(jobs: Vec<(JsValue, JsValue)>, cwd: &str, timeout_ms: u64) -> Vec<JsValue> {
    std::thread::scope(|s| {
        let handles: Vec<_> = jobs.iter().map(|(judge, input)| s.spawn(move || run_judge(judge, input, cwd, timeout_ms))).collect();
        handles.into_iter().map(|h| h.join().unwrap_or(JsValue::Null)).collect()
    })
}
