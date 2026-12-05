//! The daemon's corpus cache (port of `src/corpus-cache.js`): a root or a file read once is
//! served from memory until the KERNEL says one of the directories it came from changed.
//! WARNING: invalidation is a kernel event, never a TTL, a poll, an mtime or a hash. Directories
//! are watched, never files (git renames over its target, and a file watch would follow the dead
//! inode). All-or-nothing per entry: if one watch cannot be armed, the entry is NOT cached and the
//! fresh read is handed back; we never serve what we cannot be told about.
//! Node drops an entry from the watcher's callback, between two requests; here every public call
//! first drops the entries whose watch has fired, which is the same moment seen from a request.
//! Bounded: at most `max_roots` roots, `max_files` files and `max_file_chars` UTF-16 units of file
//! text; past a bound the read is served uncached.

use std::io;
use std::path::PathBuf;

use ctxroute_jsvalue::JsValue;

pub const MAX_ROOTS: usize = 8;
pub const MAX_FILES: usize = 16;
pub const MAX_FILE_CHARS: usize = 4_194_304;

/// A kernel notification on one directory (`ctxroute_sys::watch::DirWatch` in production).
pub trait Watch {
    fn changed(&mut self) -> bool;
}

impl Watch for ctxroute_sys::watch::DirWatch {
    fn changed(&mut self) -> bool {
        ctxroute_sys::watch::DirWatch::changed(self)
    }
}

pub type Arm = dyn Fn(&PathBuf) -> io::Result<Box<dyn Watch>>;

enum Kind {
    /// The walked snapshot; None once `release` let a derived value own what it needed (the
    /// watches stay armed, so the id still says whether that derived value is current).
    Root(Option<JsValue>),
    File(String, usize),
}

struct Entry {
    /// Unique per stored snapshot: a value derived from a snapshot is valid while this id lives.
    id: u64,
    key: String,
    kind: Kind,
    watches: Vec<Box<dyn Watch>>,
}

pub struct CorpusCache {
    arm: Box<Arm>,
    max_roots: usize,
    max_files: usize,
    max_file_chars: usize,
    entries: Vec<Entry>,
    roots: usize,
    files: usize,
    file_chars: usize,
    next_id: u64,
}

pub fn root_key(dir: &str, prefix: &str) -> String {
    format!("{dir}\u{0}{prefix}")
}

pub fn file_key(file: &str) -> String {
    format!("\u{0}\u{0}{file}")
}

/// The UTF-16 length Node's `text.length` measures.
pub fn js_length(text: &str) -> usize {
    text.encode_utf16().count()
}

impl CorpusCache {
    /// A bound of 0 takes the default, as Node's `deps.max > 0 ? deps.max : DEFAULT`.
    pub fn new(arm: Box<Arm>, max_roots: usize, max_files: usize, max_file_chars: usize) -> CorpusCache {
        let or = |v: usize, d: usize| if v > 0 { v } else { d };
        CorpusCache { arm, max_roots: or(max_roots, MAX_ROOTS), max_files: or(max_files, MAX_FILES), max_file_chars: or(max_file_chars, MAX_FILE_CHARS), entries: Vec::new(), roots: 0, files: 0, file_chars: 0, next_id: 0 }
    }

    fn drop_at(&mut self, i: usize) {
        let e = self.entries.remove(i);
        match e.kind {
            Kind::File(_, len) => {
                self.files -= 1;
                self.file_chars -= len;
            }
            Kind::Root(_) => self.roots -= 1,
        }
    }

    /// Drops every entry the kernel has reported changed (Node's watcher callbacks).
    pub fn drop_fired(&mut self) {
        let mut i = 0;
        while i < self.entries.len() {
            if self.entries[i].watches.iter_mut().any(|w| w.changed()) {
                self.drop_at(i);
            } else {
                i += 1;
            }
        }
    }

    fn position(&self, key: &str) -> Option<usize> {
        self.entries.iter().position(|e| e.key == key)
    }

    fn arm_all(&self, dirs: &[PathBuf]) -> Option<Vec<Box<dyn Watch>>> {
        dirs.iter().map(|d| (self.arm)(d).ok()).collect()
    }

    /// The id of the snapshot stored for `(dir, prefix)`, if one is stored and still valid.
    pub fn root_id(&self, dir: &str, prefix: &str) -> Option<u64> {
        let key = root_key(dir, prefix);
        self.entries.iter().find(|e| e.key == key && matches!(e.kind, Kind::Root(_))).map(|e| e.id)
    }

    /// Lets go of the texts stored for `(dir, prefix)`, keeping its watches and id: the caller
    /// derived from them what it keeps (`Corpus::derived`). A later plain read walks again.
    pub fn release(&mut self, dir: &str, prefix: &str) {
        let key = root_key(dir, prefix);
        if let Some(e) = self.entries.iter_mut().find(|e| e.key == key) && matches!(e.kind, Kind::Root(_)) {
            e.kind = Kind::Root(None);
        }
    }

    /// `cache.read(dir, prefix)`: `read` walks the disk and fills the directories it visited.
    pub fn read(&mut self, dir: &str, prefix: &str, read: &dyn Fn(&mut Vec<PathBuf>) -> io::Result<JsValue>) -> io::Result<JsValue> {
        self.drop_fired();
        let key = root_key(dir, prefix);
        if let Some(i) = self.position(&key) {
            match &self.entries[i].kind {
                Kind::Root(Some(snapshot)) => return Ok(snapshot.clone()),
                // Released texts: a plain read is a miss; the entry is walked again below.
                Kind::Root(None) => self.drop_at(i),
                Kind::File(..) => {}
            }
        }
        let mut dirs = Vec::new();
        let snapshot = read(&mut dirs)?;
        if self.roots >= self.max_roots {
            return Ok(snapshot);
        }
        let Some(watches) = self.arm_all(&dirs) else { return Ok(snapshot) };
        self.next_id += 1;
        self.entries.push(Entry { id: self.next_id, key, kind: Kind::Root(Some(snapshot.clone())), watches });
        self.roots += 1;
        Ok(snapshot)
    }

    /// Records `(dir, prefix)` as walked WITHOUT keeping its texts (`Kind::Root(None)`, the state
    /// `release` leaves): the caller derived what it keeps doc by doc, so no snapshot ever
    /// existed. `dirs` are the directories the walk visited. Same bounds and same all-or-nothing
    /// watches as `read`; the id is None when the entry is not cached (the caller then keeps
    /// nothing, exactly as an uncached `read`).
    pub fn adopt_walked(&mut self, dir: &str, prefix: &str, dirs: &[PathBuf]) -> Option<u64> {
        self.drop_fired();
        let key = root_key(dir, prefix);
        if let Some(i) = self.position(&key) {
            self.drop_at(i);
        }
        if self.roots >= self.max_roots {
            return None;
        }
        let watches = self.arm_all(dirs)?;
        self.next_id += 1;
        self.entries.push(Entry { id: self.next_id, key, kind: Kind::Root(None), watches });
        self.roots += 1;
        Some(self.next_id)
    }

    /// `cache.readFile(file)`: `read_one` reads it and fills the directory it lives in.
    pub fn read_file(&mut self, file: &str, read_one: &dyn Fn(&mut Vec<PathBuf>) -> io::Result<String>) -> io::Result<String> {
        self.drop_fired();
        let key = file_key(file);
        if let Some(i) = self.position(&key) {
            if let Kind::File(text, _) = &self.entries[i].kind {
                return Ok(text.clone());
            }
        }
        let mut dirs = Vec::new();
        let text = read_one(&mut dirs)?;
        let len = js_length(&text);
        if self.files >= self.max_files || self.file_chars + len > self.max_file_chars {
            return Ok(text);
        }
        let Some(watches) = self.arm_all(&dirs) else { return Ok(text) };
        self.next_id += 1;
        self.entries.push(Entry { id: self.next_id, key, kind: Kind::File(text.clone(), len), watches });
        self.files += 1;
        self.file_chars += len;
        Ok(text)
    }

    pub fn invalidate_all(&mut self) {
        while !self.entries.is_empty() {
            self.drop_at(0);
        }
    }

    pub fn size(&mut self) -> usize {
        self.drop_fired();
        self.roots
    }

    pub fn file_count(&mut self) -> usize {
        self.drop_fired();
        self.files
    }

    pub fn watcher_count(&mut self) -> usize {
        self.drop_fired();
        self.entries.iter().map(|e| e.watches.len()).sum::<usize>()
    }
}
