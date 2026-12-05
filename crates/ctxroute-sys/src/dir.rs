//! A directory listed in the order Node's `fs.readdirSync` lists it. libuv's `uv_fs_scandir`
//! (src/unix/fs.c) calls `scandir(3)` with `strcmp` as the comparator, so on Linux and macOS the
//! names come SORTED BY BYTES; on Windows it reads `NtQueryDirectoryFile` and keeps the order
//! NTFS returns, unsorted. `std::fs::read_dir` returns the file system's own order everywhere.
//! WARNING: THIS IS THE ONE DOOR to a directory listing in the engine: gate G17 refuses
//! `read_dir(` anywhere else. Measured on a CI runner 2026-11-27: scope-reach listed tool names in
//! another order than Node on macOS only, a divergence no Windows machine can see.
//! WARNING: never sort on Windows: Node does not, and the NTFS order is not a byte order (it
//! folds case), so sorting there would be the divergence.

use std::fs::DirEntry;
use std::io;
use std::path::Path;

/// The entries of `dir` in Node's order. Items keep `std::fs::read_dir`'s type (an entry can fail
/// alone), so callers iterate exactly as before; a failed entry sorts first.
pub fn read_dir(dir: impl AsRef<Path>) -> io::Result<std::vec::IntoIter<io::Result<DirEntry>>> {
    let mut entries: Vec<io::Result<DirEntry>> = std::fs::read_dir(dir)?.collect();
    if !cfg!(windows) {
        entries.sort_by(|a, b| a.as_ref().ok().map(DirEntry::file_name).cmp(&b.as_ref().ok().map(DirEntry::file_name)));
    }
    Ok(entries.into_iter())
}
