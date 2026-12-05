//! `DirWatch` on the real file system of the OS running the test: quiet until something changes,
//! then told of a created file, a rewritten file, a removed file and a rename over a file (the
//! way git replaces a doc). The kernel delivers asynchronously, so a change is awaited up to a
//! generous ceiling, ending at the first signal; a quiet directory must read quiet at once.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use ctxroute_sys::watch::DirWatch;

struct Tree(PathBuf);

impl Drop for Tree {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn told(w: &mut DirWatch) -> bool {
    let end = Instant::now() + Duration::from_secs(3);
    while Instant::now() < end {
        if w.changed() {
            return true;
        }
        std::thread::yield_now();
    }
    false
}

fn fresh(dir: &Path) -> DirWatch {
    let mut w = DirWatch::new(dir).expect("watch");
    assert!(!w.changed(), "a quiet directory read as changed");
    w
}

#[test]
fn the_kernel_reports_every_change_in_a_directory() {
    let t = Tree(std::env::temp_dir().join(format!("ctxroute-watch-{}", std::process::id())));
    let _ = std::fs::remove_dir_all(&t.0);
    std::fs::create_dir_all(&t.0).unwrap();
    let doc = t.0.join("a.md");
    std::fs::write(&doc, "one").unwrap();

    let mut w = fresh(&t.0);
    std::fs::write(t.0.join("b.md"), "new").unwrap();
    assert!(told(&mut w), "a created file was not reported");
    assert!(w.changed(), "a reported change did not stay reported");

    let mut w = fresh(&t.0);
    std::fs::write(&doc, "one, rewritten longer").unwrap();
    assert!(told(&mut w), "a rewritten file was not reported");

    let mut w = fresh(&t.0);
    std::fs::write(t.0.join("a.md.tmp"), "swapped").unwrap();
    let mut w2 = fresh(&t.0);
    std::fs::rename(t.0.join("a.md.tmp"), &doc).unwrap();
    assert!(told(&mut w2), "a rename over a file was not reported");
    assert!(told(&mut w), "a create then rename was not reported");

    let mut w = fresh(&t.0);
    std::fs::remove_file(t.0.join("b.md")).unwrap();
    assert!(told(&mut w), "a removed file was not reported");

    assert!(DirWatch::new(&t.0.join("missing")).is_err(), "a missing directory was watched");
}

#[test]
fn a_bounded_wait_ends_on_the_kernel_signal_or_its_bound() {
    let t = Tree(std::env::temp_dir().join(format!("ctxroute-watch-for-{}", std::process::id())));
    let _ = std::fs::remove_dir_all(&t.0);
    std::fs::create_dir_all(&t.0).unwrap();
    let mut w = DirWatch::new(&t.0).expect("watch");
    assert!(!w.wait_for(20).expect("wait"), "a quiet directory reported a change");
    std::fs::write(t.0.join("back.json"), "{}").unwrap();
    assert!(w.wait_for(3000).expect("wait"), "a created file did not end the wait");
}
