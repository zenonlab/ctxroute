//! Node's `err.message` for the file-system failures the writers name in their refusals:
//! `<CODE>: <text>, <syscall> '<path>'` (and `'<src>' -> '<dest>'` for a copy or a rename).
//! The codes a writer meets on a path an operator typed are mapped (ENOENT, EISDIR, EACCES,
//! EEXIST); any other failure keeps libuv's shape with the OS's own words (decision D58).

use std::io::{Error, ErrorKind};
use std::path::Path;

fn code_text(e: &Error) -> (&'static str, String) {
    match e.kind() {
        ErrorKind::NotFound => ("ENOENT", "no such file or directory".into()),
        ErrorKind::PermissionDenied => ("EPERM", "operation not permitted".into()),
        ErrorKind::AlreadyExists => ("EEXIST", "file already exists".into()),
        ErrorKind::IsADirectory => ("EISDIR", "illegal operation on a directory".into()),
        _ => ("EIO", e.to_string()),
    }
}

/// `fs.readFileSync(path, 'utf8')`: a directory is `EISDIR ..., read` with no path, as Node says.
pub fn read_text(path: &str) -> Result<String, String> {
    if Path::new(path).is_dir() {
        return Err("EISDIR: illegal operation on a directory, read".into());
    }
    std::fs::read(path).map(|b| String::from_utf8_lossy(&b).into_owned()).map_err(|e| one(&e, "open", path))
}

/// The path as Node's message names it. On Windows libuv reports the RESOLVED path (measured: a
/// typed `C:\x/y.socket` reads `C:\x\y.socket`, a relative `missing.json` reads
/// `<cwd>\missing.json`), which `std::path::absolute` computes the same way (GetFullPathNameW);
/// elsewhere the path as typed.
fn named(path: &str) -> String {
    if cfg!(windows) {
        std::path::absolute(path).map_or_else(|_| path.replace('/', "\\"), |p| p.to_string_lossy().into_owned())
    } else {
        path.to_string()
    }
}

/// `<CODE>: <text>, <syscall> '<path>'`.
pub fn one(e: &Error, syscall: &str, path: &str) -> String {
    let (code, text) = code_text(e);
    format!("{code}: {text}, {syscall} '{}'", named(path))
}

/// `<CODE>: <text>, <syscall> '<src>' -> '<dest>'`.
pub fn two(e: &Error, syscall: &str, src: &str, dest: &str) -> String {
    let (code, text) = code_text(e);
    format!("{code}: {text}, {syscall} '{}' -> '{}'", named(src), named(dest))
}

/// `fs.copyFileSync(src, dest)`.
pub fn copy(src: &str, dest: &str) -> Result<(), String> {
    std::fs::copy(src, dest).map(|_| ()).map_err(|e| two(&e, "copyfile", src, dest))
}

/// `fs.writeFileSync(path, text)`.
pub fn write(path: &str, text: &str) -> Result<(), String> {
    if Path::new(path).is_dir() {
        return Err(format!("EISDIR: illegal operation on a directory, open '{path}'"));
    }
    std::fs::write(path, text).map_err(|e| one(&e, "open", path))
}

/// `fs.renameSync(src, dest)`.
pub fn rename(src: &str, dest: &str) -> Result<(), String> {
    std::fs::rename(src, dest).map_err(|e| two(&e, "rename", src, dest))
}

/// `new Date().toISOString()`, the instant every backup name is stamped with.
pub fn iso_now() -> String {
    ctxroute_time::iso_now()
}
