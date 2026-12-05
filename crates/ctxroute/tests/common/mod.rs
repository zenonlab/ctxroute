//! The ONE door for what every process test of the `ctxroute` binary needs: a throwaway tree
//! removed on drop, file writers, and the daemon twins' ports, start and connection. A test file
//! takes them with `mod common;`, never a copy of its own (17 copies of `Tree` and 7 of `write`
//! lived here before, each free to drift).
//! WARNING: a helper that more than one test file needs lives HERE; one used by a single file
//! stays in that file.

#![allow(dead_code)]

use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

/// A throwaway directory, removed when the test ends (pass or panic).
pub struct Tree(pub PathBuf);

impl Drop for Tree {
    fn drop(&mut self) {
        writable(&self.0);
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// git writes its objects READ-ONLY, which Windows refuses to delete: every file under `dir` is
/// made writable before a throwaway tree is removed.
fn writable(dir: &Path) {
    for e in ctxroute_sys::dir::read_dir(dir).into_iter().flatten().flatten() {
        let p = e.path();
        if p.is_dir() {
            writable(&p);
        } else if let Ok(m) = std::fs::metadata(&p) {
            let mut perm = m.permissions();
            #[allow(clippy::permissions_set_readonly_false)]
            perm.set_readonly(false);
            let _ = std::fs::set_permissions(&p, perm);
        }
    }
}

/// A throwaway directory and the processes started over it: killed and reaped, then the
/// directory removed, when the test ends (pass or panic).
pub struct Twins(pub PathBuf, pub Vec<Child>);

impl Drop for Twins {
    fn drop(&mut self) {
        for c in &mut self.1 {
            let _ = c.kill();
            let _ = c.wait();
        }
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Writes `text` at `root/rel`, creating the directories on the way.
pub fn write(root: &Path, rel: &str, text: &str) {
    put(&root.join(rel), text);
}

/// Writes `text` at `path`, creating the directories on the way.
pub fn put(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

/// A rendezvous name unique to this test process: a Windows named pipe, or a Unix socket file.
pub fn pipe(kind: &str, tag: &str) -> String {
    if cfg!(windows) {
        format!(r"\\.\pipe\ctxroute-{kind}-test-{tag}-{}", std::process::id())
    } else {
        std::env::temp_dir().join(format!("ctxroute-{kind}-test-{tag}-{}.sock", std::process::id())).to_string_lossy().into_owned()
    }
}

/// The hooks' journal of a state dir, each line stripped of what differs between two runs: the
/// timestamp (first word), and everything from ` at=` or ` pid=` on.
pub fn hooks_journal(state: &Path) -> Vec<String> {
    let text = std::fs::read_to_string(state.join("ctxroute-hooks.log")).unwrap_or_default();
    text.lines()
        .filter(|l| !l.is_empty())
        .map(|l| {
            let l = l.split_once(' ').map_or(l, |(_, r)| r);
            [l.find(" at="), l.find(" pid=")].into_iter().flatten().min().map_or(l, |i| &l[..i]).to_string()
        })
        .collect()
}

/// The state files of a dir (journals excepted), sorted by name, with their text.
pub fn files(state: &Path) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = ctxroute_sys::dir::read_dir(state)
        .map(|d| d.flatten().filter(|e| e.path().is_file()).map(|e| (e.file_name().to_string_lossy().into_owned(), std::fs::read_to_string(e.path()).unwrap_or_default())).filter(|(n, _)| !n.ends_with(".log")).collect())
        .unwrap_or_default();
    out.sort();
    out
}

/// `n` consecutive free ports, never handed twice in this process and taken BELOW the kernels'
/// ephemeral ranges (Windows and Linux start at 32768 or above): the tests' own client
/// connections draw ephemeral ports, and one of them landing on a daemon's second port before it
/// binds made that daemon unreachable (measured with parallel tests).
pub fn reserve(n: u16) -> u16 {
    use std::sync::atomic::{AtomicU16, Ordering::SeqCst};
    static NEXT: AtomicU16 = AtomicU16::new(0);
    let _ = NEXT.compare_exchange(0, 20000 + (std::process::id() % 500) as u16 * 20, SeqCst, SeqCst);
    loop {
        let base = NEXT.fetch_add(n, SeqCst);
        assert!(base < 32000, "no free port block left below the ephemeral range");
        if (base..base + n).all(|p| TcpListener::bind(("127.0.0.1", p)).is_ok()) {
            return base;
        }
    }
}

pub fn free_port() -> u16 {
    reserve(1)
}

/// A base port whose next port is free too (`http.listeners: 2` listens on both).
pub fn free_pair() -> u16 {
    reserve(2)
}

/// Starts a daemon (Node's or ours) over the throwaway corpus of `base`, its state in
/// `base/state-<side>`, listening on `port`.
pub fn start(mut cmd: Command, base: &Path, side: &str, port: u16) -> Child {
    cmd.env("CTXROUTE_STATE_DIR", base.join(format!("state-{side}")))
        .env("CTXROUTE_CONFIG_PATH", base.join("config.json"))
        .env("CTXROUTE_FILEDOCS_DIR", base.join("file"))
        .env("CTXROUTE_DOCS_DIR", base.join("mcp"))
        .env("CTXROUTE_SKILLS_DIR", base.join("skills"))
        .env("CTXROUTE_HTTP_PORT", port.to_string())
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    cmd.spawn().expect("spawn daemon")
}

/// Waits until `done` holds, bounded at 6 s; the process's own lines or exit are the signal, the
/// 10 ms pause only spaces the polls of a fact no kernel event announces to a test.
pub fn until(what: &str, done: &mut dyn FnMut() -> bool) {
    let deadline = Instant::now() + Duration::from_secs(6);
    while !done() {
        assert!(Instant::now() < deadline, "assert: timed out waiting for {what}");
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// Connects once the daemon listens: the kernel says "refused" until then (bounded at 8 s).
pub fn connect(port: u16) -> TcpStream {
    let deadline = Instant::now() + Duration::from_secs(8);
    loop {
        match TcpStream::connect(("127.0.0.1", port)) {
            Ok(s) => {
                s.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
                return s;
            }
            Err(e) if Instant::now() < deadline => {
                let _ = e;
                std::thread::yield_now();
            }
            Err(e) => panic!("daemon on {port} never listened: {e}"),
        }
    }
}
