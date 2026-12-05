//! Reading the doc corpus (port of `src/corpus.js`): a root is walked depth first in the order
//! the OS lists it, every `*.md` read as UTF-8 into `{ doc, text }` with `doc` the path relative
//! to the root joined by `/`; a single doc is read by its path.
//! WARNING: the cache is OFF by default and only the daemon turns it on. Every spawned hook, the
//! lint, `explain` and every differential walk the disk exactly as before, so a cached engine is
//! never compared against a frozen oracle.
#![forbid(unsafe_code)]

pub mod cache;

use std::io;
use std::path::PathBuf;

use ctxroute_jsvalue::{JsStr, JsValue, object};

use cache::{Arm, CorpusCache};

fn join(dir: &str, name: &str) -> String {
    let (d, n) = (JsStr::from(dir), JsStr::from(name));
    let joined = if cfg!(windows) { ctxroute_paths::nodepath::win32_join(&[&d, &n]) } else { ctxroute_paths::nodepath::posix_join(&[&d, &n]) };
    joined.to_utf8_lossy()
}

/// The directory a doc lives in, the one its cache entry watches. Node takes `path.dirname`; the
/// value only names the watched directory (never a published address), so std's parent of the
/// same path is used, `.` for a bare name, as `path.dirname` answers.
fn dirname(file: &str) -> String {
    match std::path::Path::new(file).parent() {
        Some(p) if !p.as_os_str().is_empty() => p.to_string_lossy().into_owned(),
        _ => ".".to_string(),
    }
}

fn read_text(file: &str) -> io::Result<String> {
    std::fs::read(file).map(|b| String::from_utf8_lossy(&b).into_owned())
}

/// `walk(dir, prefix, dirsOut)`: every `*.md` under `dir`, depth first, `dirs` filled with every
/// directory visited (the set the cache watches).
pub fn walk(dir: &str, prefix: &str, dirs: &mut Vec<PathBuf>) -> io::Result<Vec<JsValue>> {
    // The listing stays sequential and depth first (it decides the order and the directories
    // watched); the file READS run in parallel, which is what cost a cold process ~250 ms on a
    // 3,278-doc corpus (measured 2026-11-27).
    let mut files = Vec::new();
    let listing = list(dir, prefix, dirs, &mut files);
    let texts = read_all(&files);
    // WARNING: errors keep Node's sequential order: a file read failing before the point where the
    // listing failed is the error returned, else the listing's own.
    let mut out = Vec::with_capacity(files.len());
    for ((rel, _), text) in files.iter().zip(texts) {
        out.push(object(vec![("doc", JsValue::from(rel.as_str())), ("text", JsValue::from(text?.as_str()))]));
    }
    listing.map(|()| out)
}

/// `walk(dir, prefix, dirs).map(|docs| docs.iter().map(per_doc))`, without ever holding every
/// text at once: each doc is read and handed to `per_doc` as the same `{ doc, text }` object
/// `walk` gives, on every core, and its text is dropped as soon as `per_doc` returns.
/// WARNING: the errors are `walk`'s, in `walk`'s order (a read failing before the point where the
/// listing failed wins, else the listing's own).
pub fn walk_each<U: Send>(dir: &str, prefix: &str, dirs: &mut Vec<PathBuf>, per_doc: &(dyn Fn(&JsValue) -> U + Sync)) -> io::Result<Vec<U>> {
    let mut files = Vec::new();
    let listing = list(dir, prefix, dirs, &mut files);
    let done = par_map(&files, |(rel, p)| read_text(p).map(|text| per_doc(&object(vec![("doc", JsValue::from(rel.as_str())), ("text", JsValue::from(text.as_str()))]))));
    let mut out = Vec::with_capacity(done.len());
    for one in done {
        out.push(one?);
    }
    listing.map(|()| out)
}

/// Every `(rel, path)` of a `*.md` under `dir`, depth first in the order the OS lists them; stops
/// at the first listing error, the files found before it kept.
fn list(dir: &str, prefix: &str, dirs: &mut Vec<PathBuf>, files: &mut Vec<(String, String)>) -> io::Result<()> {
    dirs.push(PathBuf::from(dir));
    for e in ctxroute_sys::dir::read_dir(dir)? {
        let e = e?;
        let name = e.file_name().to_string_lossy().into_owned();
        let rel = format!("{prefix}{name}");
        let path = join(dir, &name);
        if e.file_type()?.is_dir() {
            list(&path, &format!("{rel}/"), dirs, files)?;
        } else if name.ends_with(".md") {
            files.push((rel, path));
        }
    }
    Ok(())
}

/// The texts of `files`, in their order, read in parallel.
fn read_all(files: &[(String, String)]) -> Vec<io::Result<String>> {
    par_map(files, |(_, p)| read_text(p))
}

/// `items.iter().map(f).collect()`, the SAME vector in the SAME order, computed by as many
/// threads as the machine has cores (at most 8); under 64 items, on the calling thread. The one
/// door for per-doc parallel work (reading, parsing): `f` MUST depend on its item alone.
/// WARNING: a panic in `f` is re-raised on the caller, as the sequential map would.
pub fn par_map<T: Sync, U: Send>(items: &[T], f: impl Fn(&T) -> U + Sync) -> Vec<U> {
    let threads = std::thread::available_parallelism().map_or(1, std::num::NonZeroUsize::get).min(8);
    if threads <= 1 || items.len() < 64 {
        return items.iter().map(f).collect();
    }
    let chunk = items.len().div_ceil(threads);
    let f = &f;
    std::thread::scope(|s| {
        let parts: Vec<_> = items.chunks(chunk).map(|part| s.spawn(move || part.iter().map(f).collect::<Vec<_>>())).collect();
        parts.into_iter().flat_map(|h| h.join().unwrap_or_else(|e| std::panic::resume_unwind(e))).collect()
    })
}

/// The corpus reader of one process; `enable_cache` is the daemon's alone.
#[derive(Default)]
pub struct Corpus {
    cache: Option<CorpusCache>,
    /// Values derived from a cached snapshot, by root key: `(snapshot id, value)`. Read only
    /// while that same snapshot is the cached one, so a kernel-reported change (which drops the
    /// snapshot) drops the derived value with it. Empty when the cache is off.
    memo: std::collections::HashMap<String, (u64, std::sync::Arc<dyn std::any::Any + Send + Sync>)>,
    /// Values derived by `read_derived` from a KEPT snapshot, by (root key, value type): several
    /// readers may derive from one root, unlike `memo` (one value per root, texts released).
    read_memo: std::collections::HashMap<(String, std::any::TypeId), (u64, std::sync::Arc<dyn std::any::Any + Send + Sync>)>,
}

/// The production watch: the kernel's word on one directory.
pub fn kernel_watch() -> Box<Arm> {
    Box::new(|d: &PathBuf| ctxroute_sys::watch::DirWatch::new(d).map(|w| Box::new(w) as Box<dyn cache::Watch>))
}

impl Corpus {
    pub fn enable_cache(&mut self, arm: Box<Arm>, max_roots: usize, max_files: usize, max_file_chars: usize) {
        self.disable_cache();
        self.cache = Some(CorpusCache::new(arm, max_roots, max_files, max_file_chars));
    }

    pub fn disable_cache(&mut self) {
        self.memo.clear();
        self.read_memo.clear();
        if let Some(c) = self.cache.as_mut() {
            c.invalidate_all();
        }
        self.cache = None;
    }

    /// Is the cache on (the daemon)? A spawned hook walks the disk at every call.
    pub fn caching(&self) -> bool {
        self.cache.is_some()
    }

    pub fn cache_size(&mut self) -> usize {
        self.cache.as_mut().map_or(0, CorpusCache::size)
    }

    pub fn cached_files(&mut self) -> usize {
        self.cache.as_mut().map_or(0, CorpusCache::file_count)
    }

    pub fn cached_watchers(&mut self) -> usize {
        self.cache.as_mut().map_or(0, CorpusCache::watcher_count)
    }

    /// `readCorpus(dir, prefix)`: the `[{doc, text}]` array, from the cache when it is on.
    pub fn read_corpus(&mut self, dir: &str, prefix: &str) -> io::Result<JsValue> {
        let fresh = |dirs: &mut Vec<PathBuf>| walk(dir, prefix, dirs).map(JsValue::Array);
        match self.cache.as_mut() {
            Some(c) => c.read(dir, prefix, &fresh),
            None => fresh(&mut Vec::new()),
        }
    }

    /// `derive(read_corpus(dir, prefix))`, computed ONCE per cached snapshot: the daemon reuses
    /// it until the kernel reports a change under `dir`; without the cache it is computed on
    /// every call, exactly as before. WARNING: `derive` MUST be a pure function of the corpus
    /// alone; anything else it read (config, payload) would be served stale.
    /// Once derived, the cached TEXTS are released (the watches stay): the derived value is what
    /// the daemon keeps, and the texts were a second copy of the corpus (15 MiB of 7.1 M UTF-16
    /// units on the real one, measured 2026-11-27).
    /// WARNING: the kernel's word is read BEFORE the memo (`drop_fired`): a fired change drops the
    /// snapshot, its id with it, and the memo no longer matches.
    pub fn derived<T: std::any::Any + Send + Sync>(&mut self, dir: &str, prefix: &str, derive: &dyn Fn(&JsValue) -> T) -> io::Result<std::sync::Arc<T>> {
        self.derived_each(dir, prefix, &|d: &JsValue| d.clone(), &|docs: Vec<JsValue>| derive(&JsValue::Array(docs)))
    }

    /// `derived`, built doc by doc: `per_doc` turns each `{ doc, text }` into what is kept (on
    /// every core), `assemble` makes the value from those, in corpus order. The texts never all
    /// live at once, and the previous value is let go BEFORE the new one is built.
    /// WARNING (memory, measured 2026-11-27 on the 3,281-doc fleet corpus): built from the whole
    /// corpus with the stale value still held, a re-derivation peaked at 68.7 MiB of live heap
    /// for 26.9 MiB kept (old value + every text + new value), and the Windows heap keeps a
    /// peak committed: the daemon went from 72 to 153 MiB on ONE doc edit. NEVER read the whole
    /// corpus here, NEVER keep the stale value while deriving.
    /// WARNING: `per_doc` and `assemble` MUST be pure functions of the corpus alone, as `derived`.
    pub fn derived_each<U: Send, T: std::any::Any + Send + Sync>(&mut self, dir: &str, prefix: &str, per_doc: &(dyn Fn(&JsValue) -> U + Sync), assemble: &dyn Fn(Vec<U>) -> T) -> io::Result<std::sync::Arc<T>> {
        let key = cache::root_key(dir, prefix);
        let current = |s: &mut Self| {
            let c = s.cache.as_mut()?;
            c.drop_fired();
            let id = c.root_id(dir, prefix)?;
            let (at, value) = s.memo.get(&key)?;
            (*at == id).then(|| value.clone().downcast::<T>().ok()).flatten()
        };
        if let Some(v) = current(self) {
            return Ok(v);
        }
        // The stale value is never served again (its snapshot id is gone): drop it now, so it is
        // not alive beside the new one.
        self.memo.remove(&key);
        let mut dirs = Vec::new();
        let value = std::sync::Arc::new(assemble(walk_each(dir, prefix, &mut dirs, per_doc)?));
        if let Some(c) = self.cache.as_mut()
            && let Some(id) = c.adopt_walked(dir, prefix, &dirs)
        {
            self.memo.insert(key, (id, value.clone()));
        }
        Ok(value)
    }

    /// Node's `deriveCorpus(dir, prefix, name, fn)` on a root whose texts are KEPT (a root read by
    /// `read_corpus`, such as `mcp/`): `derive` runs once per cached snapshot and its value is
    /// kept beside the texts, one per value type; without the cache it runs at every call.
    /// WARNING: NEVER on a root derived by `derived`/`derived_each` (the file corpus): that root's
    /// texts are released, so a plain read walks it again and replaces the snapshot, and the two
    /// readers would evict each other at every action. Such a root carries its fact in its own
    /// derived value (`adapters::file::Parsed`).
    /// WARNING: `derive` MUST be a pure function of the corpus alone, as `derived`.
    pub fn read_derived<T: std::any::Any + Send + Sync>(&mut self, dir: &str, prefix: &str, derive: &dyn Fn(&JsValue) -> T) -> io::Result<std::sync::Arc<T>> {
        let corpus = self.read_corpus(dir, prefix)?;
        let Some(id) = self.cache.as_ref().and_then(|c| c.root_id(dir, prefix)) else {
            return Ok(std::sync::Arc::new(derive(&corpus)));
        };
        let key = (cache::root_key(dir, prefix), std::any::TypeId::of::<T>());
        if let Some((at, value)) = self.read_memo.get(&key)
            && *at == id
            && let Ok(value) = value.clone().downcast::<T>()
        {
            return Ok(value);
        }
        let value = std::sync::Arc::new(derive(&corpus));
        self.read_memo.insert(key, (id, value.clone()));
        Ok(value)
    }

    /// `readCorpus(dir, prefix, dirsOut)`: always the disk, never the cache.
    pub fn read_corpus_with_dirs(&self, dir: &str, prefix: &str, dirs: &mut Vec<PathBuf>) -> io::Result<JsValue> {
        walk(dir, prefix, dirs).map(JsValue::Array)
    }

    /// `readDoc(file)`.
    pub fn read_doc(&mut self, file: &str) -> io::Result<String> {
        let one = |dirs: &mut Vec<PathBuf>| {
            dirs.push(PathBuf::from(dirname(file)));
            read_text(file)
        };
        match self.cache.as_mut() {
            Some(c) => c.read_file(file, &one),
            None => read_text(file),
        }
    }
}
