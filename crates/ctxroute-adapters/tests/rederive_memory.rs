//! What the daemon HOLDS after the doc corpus changes under it: the corpus is copied to a
//! throwaway directory, derived through the daemon's own cache (`Corpus::derived`, kernel
//! watches), then one doc is edited and the corpus derived again, three times. Prints a
//! `REDERIVE:` line with the live heap (`ctxroute_sys::alloc::Counting`) after each derivation
//! and the highest live heap seen while deriving. Reads `CTXROUTE_MEMORY_CORPUS`; SKIPPED
//! without it.
//! WARNING: the live heap after a re-derivation MUST stay at the first one's level (a growth
//! means the previous snapshot is still held somewhere), and deriving MUST NOT peak above 1.5
//! times what is held (the stale value or every text alive beside the new value).

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicIsize, Ordering};
use std::time::{Duration, Instant};

use ctxroute_jsops::prop;
use ctxroute_jsvalue::JsValue;
use ctxroute_sys::alloc::{Counting, live_bytes};

#[global_allocator]
static A: Counting = Counting;

fn mib(b: isize) -> f64 {
    b as f64 / 1_048_576.0
}

/// Removes the throwaway copy when the test ends, even on a failed assert.
struct Scratch(PathBuf);

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn copy_tree(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for e in ctxroute_sys::dir::read_dir(from.to_str().unwrap()).unwrap() {
        let e = e.unwrap();
        let (src, dst) = (e.path(), to.join(e.file_name()));
        if e.file_type().unwrap().is_dir() {
            copy_tree(&src, &dst);
        } else {
            std::fs::copy(&src, &dst).unwrap();
        }
    }
}

/// The highest live heap seen while deriving.
static PEAK: AtomicIsize = AtomicIsize::new(0);

fn note_peak() {
    PEAK.fetch_max(live_bytes(), Ordering::Relaxed);
}

/// The same per-doc work as the file adapter (`parse_one`): the doc's declaration and body.
fn parse_one(d: &JsValue) -> ctxroute_frontmatter::Parsed {
    let p = ctxroute_frontmatter::parse(&prop(d, &"text".into()));
    note_peak();
    p
}

fn assemble(docs: Vec<ctxroute_frontmatter::Parsed>) -> Vec<ctxroute_frontmatter::Parsed> {
    note_peak();
    docs
}

#[test]
fn a_changed_corpus_is_held_once() {
    let Ok(root) = std::env::var("CTXROUTE_MEMORY_CORPUS") else {
        println!("SKIPPED: CTXROUTE_MEMORY_CORPUS not set");
        return;
    };
    let scratch = Scratch(std::env::temp_dir().join(format!("ctxroute-rederive-{}", std::process::id())));
    copy_tree(Path::new(&root), &scratch.0);
    let dir = scratch.0.to_str().unwrap().to_string();
    let edited = ctxroute_sys::dir::read_dir(&dir).unwrap().filter_map(Result::ok).map(|e| e.path()).find(|p| p.extension().is_some_and(|x| x == "md")).expect("assert: the corpus holds a top-level .md doc");
    let mut corpus = ctxroute_corpus::Corpus::default();
    corpus.enable_cache(ctxroute_corpus::kernel_watch(), 0, 0, 0);
    let start = live_bytes();
    let first = corpus.derived_each(&dir, "docs/", &parse_one, &assemble).unwrap();
    let docs = first.len();
    let mut held = vec![live_bytes() - start];
    // WARNING: only a WEAK reference to the current value: a strong one would keep the stale value
    // alive beside the new one, which is the very peak this test judges (the daemon holds none).
    // The weak reference keeps the allocation's address, so no new value can reuse it.
    let mut current = Arc::downgrade(&first);
    drop(first);
    for round in 1..=3 {
        std::fs::write(&edited, format!("{}\n<!-- edit {round} -->\n", std::fs::read_to_string(&edited).unwrap())).unwrap();
        let deadline = Instant::now() + Duration::from_secs(5);
        loop {
            let next = corpus.derived_each(&dir, "docs/", &parse_one, &assemble).unwrap();
            if !std::ptr::eq(Arc::as_ptr(&next), current.as_ptr()) {
                current = Arc::downgrade(&next);
                break;
            }
            assert!(Instant::now() < deadline, "assert: the kernel never reported the edit of round {round}");
            std::thread::sleep(Duration::from_millis(5));
        }
        held.push(live_bytes() - start);
    }
    let held_mib: Vec<String> = held.iter().map(|b| format!("{:.1}", mib(*b))).collect();
    println!("REDERIVE: {docs} docs | held after each derivation {} MiB | peak while deriving {:.1} MiB", held_mib.join(" / "), mib(PEAK.load(Ordering::Relaxed) - start));
    let (base, last) = (held[0], *held.last().unwrap());
    assert!(last <= base + base / 20, "assert: the heap grew from {:.1} to {:.1} MiB across re-derivations", mib(base), mib(last));
    // Deriving holds the value being built plus the texts in flight on each core, never the stale
    // value nor every text: measured 2026-11-27 before the fix, 68.7 MiB peak for 26.9 held.
    let peak = PEAK.load(Ordering::Relaxed) - start;
    assert!(peak <= base + base / 2, "assert: deriving peaked at {:.1} MiB for {:.1} MiB held", mib(peak), mib(base));
}
