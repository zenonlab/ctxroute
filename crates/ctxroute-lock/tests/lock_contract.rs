//! The lock is judged on the real disk, against Node's `src/lock.js` contending for the SAME
//! directories: a Rust holder must stop a Node contender and the reverse, both must agree on what
//! a dead holder looks like, and a counter incremented under the lock by Rust threads and a Node
//! process at once must lose no increment.

use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use ctxroute_lock::{HOLDER_FILE, Options, with_lock};

struct Tree(PathBuf);

impl Tree {
    fn new(name: &str) -> Tree {
        let dir = std::env::temp_dir().join(format!("ctxroute-lock-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        Tree(dir)
    }
}

impl Drop for Tree {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn opts(timeout_ms: u64, unidentified_ms: u64) -> Options {
    Options { timeout_ms, unidentified_ms }
}

fn lock_js() -> String {
    let root = std::env::var("CTXROUTE_NODE_ORACLE").expect("CTXROUTE_NODE_ORACLE names the Node ctxroute checkout");
    Path::new(&root).join("src").join("lock.js").to_string_lossy().replace('\\', "/")
}

/// Runs `script` in Node with `lock` bound to src/lock.js and `args` to the extra arguments.
fn node(script: &str, args: &[&str]) -> Child {
    let body = format!("const lock = require({:?}); const args = process.argv.slice(1); {script}", lock_js());
    Command::new("node").arg("-e").arg(body).args(args).stdout(Stdio::piped()).spawn().expect("node runs")
}

fn node_output(child: Child) -> String {
    String::from_utf8(child.wait_with_output().expect("node ends").stdout).expect("utf8").trim().to_string()
}

fn wait_for(p: &Path) {
    let start = Instant::now();
    while !p.exists() {
        assert!(start.elapsed() < Duration::from_secs(5), "{} never appeared", p.display());
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn lock_contract_equals_node() {
    // (1) Fresh checkout: no parent chain yet; the lock creates it, runs, and leaves nothing.
    let t = Tree::new("fresh");
    let dir = t.0.join("state").join(".lock-x");
    assert_eq!(with_lock(&dir, || 7, &opts(500, 5000)), Some(7));
    assert!(!dir.exists(), "a released lock leaves its directory behind");

    // (2) A live Rust holder stops a Rust contender (kernel says alive) and a Node contender (pid).
    let t = Tree::new("rust-holder");
    let dir = t.0.join(".lock-a");
    let (release, wait) = mpsc::channel::<()>();
    let (ready, is_ready) = mpsc::channel::<()>();
    let held = dir.clone();
    let holder = std::thread::spawn(move || with_lock(&held, || { ready.send(()).unwrap(); wait.recv().unwrap(); }, &opts(500, 5000)));
    is_ready.recv().unwrap();
    assert_eq!(with_lock(&dir, || (), &opts(200, 0)), None, "a live Rust holder was taken over by a Rust contender");
    let n = node("console.log(lock.withLock(args[0], () => 'ran', { timeoutMs: 200, fallback: 'refused' }))", &[dir.to_str().unwrap()]);
    assert_eq!(node_output(n), "refused", "a Node contender took a live Rust holder's lock");
    release.send(()).unwrap();
    assert_eq!(holder.join().unwrap(), Some(()));

    // (3) A holder whose pid the kernel no longer knows is freed at once, without the clock.
    let t = Tree::new("rust-dead");
    let dir = t.0.join(".lock-b");
    std::fs::create_dir_all(&dir).unwrap();
    let mut gone = Command::new("node").arg("-e").arg("").spawn().unwrap();
    let dead_pid = gone.id();
    gone.wait().unwrap();
    std::fs::write(dir.join(HOLDER_FILE), dead_pid.to_string()).unwrap();
    let start = Instant::now();
    assert_eq!(with_lock(&dir, || 1, &opts(2000, 60_000)), Some(1), "a dead Rust holder was not freed");
    assert!(start.elapsed() < Duration::from_millis(1000), "freeing a dead holder waited for the clock");
    // ... and Node, reading the same holder file, reaches the same verdict through its pid.
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join(HOLDER_FILE), dead_pid.to_string()).unwrap();
    let n = node("console.log(lock.withLock(args[0], () => 'ran', { timeoutMs: 1000, fallback: 'refused' }))", &[dir.to_str().unwrap()]);
    assert_eq!(node_output(n), "ran", "Node did not free the same dead holder");

    // (4) A pid that exists is NEVER forced, however old the lock (the clock would let a second
    // writer in beside a descheduled one)...
    let t = Tree::new("pid");
    let dir = t.0.join(".lock-c");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join(HOLDER_FILE), format!(" {} \n", std::process::id())).unwrap();
    assert_eq!(with_lock(&dir, || (), &opts(200, 0)), None, "a holder whose pid exists was forced");
    // ... a pid the OS no longer knows is freed at once, without the clock...
    std::fs::write(dir.join(HOLDER_FILE), dead_pid.to_string()).unwrap();
    let start = Instant::now();
    assert_eq!(with_lock(&dir, || 2, &opts(2000, 60_000)), Some(2), "a holder whose pid is gone was kept");
    assert!(start.elapsed() < Duration::from_millis(1500), "freeing a dead pid waited for the clock");
    // ... and with no pid yet (died between mkdir and the write) or no valid one, the clock decides.
    for content in [None, Some("abc"), Some("0"), Some("1.5")] {
        std::fs::create_dir_all(&dir).unwrap();
        if let Some(c) = content {
            std::fs::write(dir.join(HOLDER_FILE), c).unwrap();
        }
        assert_eq!(with_lock(&dir, || (), &opts(200, 60_000)), None, "a young unidentified holder {content:?} was forced");
        assert_eq!(with_lock(&dir, || 3, &opts(2000, 0)), Some(3), "an unidentified holder {content:?} older than the clock was kept");
    }

    // (5) A live Node holder stops a Rust contender.
    let t = Tree::new("node-holder");
    let dir = t.0.join(".lock-d");
    let flag = t.0.join("held");
    std::fs::create_dir_all(&t.0).unwrap();
    let n = node("lock.withLock(args[0], () => { require('fs').writeFileSync(args[1], ''); const end = Date.now() + 800; while (Date.now() < end) {} }); console.log('done')", &[dir.to_str().unwrap(), flag.to_str().unwrap()]);
    wait_for(&flag);
    assert_eq!(with_lock(&dir, || (), &opts(200, 0)), None, "a live Node holder was taken over");
    assert_eq!(node_output(n), "done");

    // (6) Mutual exclusion across implementations: no increment is lost.
    let t = Tree::new("count");
    std::fs::create_dir_all(&t.0).unwrap();
    let counter = t.0.join("n");
    std::fs::write(&counter, "0").unwrap();
    let dir = t.0.join(".lock-e");
    let bump = "const fs = require('fs'); let ran = 0; for (let i = 0; i < 40; i++) ran += lock.withLock(args[0], () => { fs.writeFileSync(args[1], String(Number(fs.readFileSync(args[1], 'utf8')) + 1)); return 1; }, { timeoutMs: 8000, fallback: 0 }); console.log(ran === 40 ? 'ok' : 'timed out ' + (40 - ran))";
    let n = node(bump, &[dir.to_str().unwrap(), counter.to_str().unwrap()]);
    let threads: Vec<_> = (0..4)
        .map(|_| {
            let (dir, counter) = (dir.clone(), counter.clone());
            std::thread::spawn(move || {
                for _ in 0..40 {
                    let done = with_lock(&dir, || {
                        let v: u32 = std::fs::read_to_string(&counter).unwrap().trim().parse().unwrap();
                        std::fs::write(&counter, (v + 1).to_string()).unwrap();
                    }, &opts(8000, 5000));
                    assert_eq!(done, Some(()), "a Rust contender timed out");
                }
            })
        })
        .collect();
    threads.into_iter().for_each(|h| h.join().unwrap());
    assert_eq!(node_output(n), "ok");
    assert_eq!(std::fs::read_to_string(&counter).unwrap(), "200", "an increment was lost: the lock let two holders in");
}
