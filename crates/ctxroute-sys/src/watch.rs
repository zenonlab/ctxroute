//! A kernel notification that something changed in ONE directory (port of the `fs.watch(dir)` the
//! daemon hands its corpus cache). The kernel sets it; `changed()` only READS it, never waits, so
//! a cache asks "has the kernel told me?" at the moment it would serve, with no timer, no poll of
//! the files and no mtime (doc corpus-cache: invalidation is a kernel event).
//! Covered: entries created, removed, renamed, and a file's content or size, in that directory
//! (not below it: the caller watches every directory it walked, as Node does).
//! - Windows: `FindFirstChangeNotificationW` (Kernel32, page updated 2025-07-01): FILE_NAME 0x1,
//!   DIR_NAME 0x2, ATTRIBUTES 0x4, SIZE 0x8, LAST_WRITE 0x10; failure = INVALID_HANDLE_VALUE; the
//!   path must be absolute. Documented limits: size and last-write are seen "when the cache is
//!   sufficiently flushed" (Node's `fs.watch` sits on the same kernel service), and the directory
//!   ITSELF is not reported (its parent's watch sees it).
//! - Linux: inotify, non-blocking: any queued event is a change.
//! - macOS: kqueue EVFILT_VNODE on the directory AND on every file in it, because a directory
//!   vnode is not told of a file's content changing in place.
//! - Any other OS: `Err(Unsupported)`; the caller then does not cache (fail-open).

use std::io;
use std::path::Path;

pub struct DirWatch {
    inner: imp::Watch,
    seen: bool,
}

impl DirWatch {
    /// Starts watching `dir`. An error means "cannot be told": never cache what it covers.
    pub fn new(dir: &Path) -> io::Result<DirWatch> {
        let abs = std::path::absolute(dir)?;
        Ok(DirWatch { inner: imp::Watch::new(&abs)?, seen: false })
    }

    /// Whether the kernel has reported any change since creation (sticky once true).
    pub fn changed(&mut self) -> bool {
        if !self.seen {
            self.seen = self.inner.fired();
        }
        self.seen
    }

    /// Blocks until the kernel reports the next change in the directory, then re-arms (the
    /// daemon's watch on its own code: woken by the kernel, never by a timer).
    pub fn wait(&mut self) -> io::Result<()> {
        self.inner.wait()
    }

    /// Blocks until the kernel reports a change (`Ok(true)`, re-armed) or `ms` pass (`Ok(false)`):
    /// the doctor's wait for a file to reappear, woken by the kernel, its fallback tick bounded.
    pub fn wait_for(&mut self, ms: u32) -> io::Result<bool> {
        self.inner.wait_for(ms)
    }
}

#[cfg(windows)]
mod imp {
    use std::ffi::c_void;
    use std::io;
    use std::os::windows::ffi::OsStrExt;
    use std::path::Path;

    type Handle = *mut c_void;
    const INVALID_HANDLE_VALUE: Handle = -1isize as Handle;
    const FILTER: u32 = 0x1 | 0x2 | 0x4 | 0x8 | 0x10;
    const WAIT_OBJECT_0: u32 = 0;

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn FindFirstChangeNotificationW(path: *const u16, subtree: i32, filter: u32) -> Handle;
        fn FindCloseChangeNotification(handle: Handle) -> i32;
        fn FindNextChangeNotification(handle: Handle) -> i32;
        fn WaitForSingleObject(handle: Handle, ms: u32) -> u32;
    }

    const INFINITE: u32 = 0xFFFF_FFFF;

    pub struct Watch(Handle);

    impl Watch {
        pub fn new(dir: &Path) -> io::Result<Watch> {
            let wide: Vec<u16> = dir.as_os_str().encode_wide().chain(Some(0)).collect();
            // SAFETY: `wide` is a NUL-terminated UTF-16 path that outlives the call.
            let h = unsafe { FindFirstChangeNotificationW(wide.as_ptr(), 0, FILTER) };
            if h == INVALID_HANDLE_VALUE { Err(io::Error::last_os_error()) } else { Ok(Watch(h)) }
        }

        pub fn fired(&mut self) -> bool {
            // SAFETY: a live notification handle; a zero timeout only reads its state.
            unsafe { WaitForSingleObject(self.0, 0) == WAIT_OBJECT_0 }
        }

        pub fn wait(&mut self) -> io::Result<()> {
            // SAFETY: a live notification handle: wait for it, then ask for the next change.
            unsafe {
                if WaitForSingleObject(self.0, INFINITE) != WAIT_OBJECT_0 || FindNextChangeNotification(self.0) == 0 {
                    return Err(io::Error::last_os_error());
                }
            }
            Ok(())
        }

        pub fn wait_for(&mut self, ms: u32) -> io::Result<bool> {
            const WAIT_TIMEOUT: u32 = 0x102;
            // SAFETY: a live notification handle, waited for at most `ms`, re-armed when it fired.
            unsafe {
                match WaitForSingleObject(self.0, ms) {
                    WAIT_OBJECT_0 if FindNextChangeNotification(self.0) != 0 => Ok(true),
                    WAIT_TIMEOUT => Ok(false),
                    _ => Err(io::Error::last_os_error()),
                }
            }
        }
    }

    impl Drop for Watch {
        fn drop(&mut self) {
            // SAFETY: the handle came from FindFirstChangeNotificationW and is closed once.
            unsafe { FindCloseChangeNotification(self.0) };
        }
    }
}

#[cfg(target_os = "linux")]
mod imp {
    use std::ffi::{CString, c_char, c_int};
    use std::io;
    use std::os::unix::ffi::OsStrExt;
    use std::path::Path;

    const IN_NONBLOCK: c_int = 0o4000;
    const IN_CLOEXEC: c_int = 0o2_000_000;
    // IN_MODIFY | IN_ATTRIB | IN_CLOSE_WRITE | IN_MOVED_FROM | IN_MOVED_TO | IN_CREATE | IN_DELETE
    // | IN_DELETE_SELF | IN_MOVE_SELF (linux/inotify.h).
    const MASK: u32 = 0x2 | 0x4 | 0x8 | 0x40 | 0x80 | 0x100 | 0x200 | 0x400 | 0x800;

    unsafe extern "C" {
        fn inotify_init1(flags: c_int) -> c_int;
        fn inotify_add_watch(fd: c_int, path: *const c_char, mask: u32) -> c_int;
        // WARNING: the C runtime's signature (`void *`), the same as net_unix.rs: two declarations of
        // one C symbol MUST agree (`clashing_extern_declarations`, measured on Linux 2026-11-27).
        fn read(fd: c_int, buf: *mut std::ffi::c_void, count: usize) -> isize;
        fn close(fd: c_int) -> c_int;
        fn poll(fds: *mut PollFd, nfds: std::ffi::c_ulong, timeout: c_int) -> c_int;
    }

    #[repr(C)]
    struct PollFd {
        fd: c_int,
        events: i16,
        revents: i16,
    }

    const POLLIN: i16 = 0x1;

    pub struct Watch(c_int);

    impl Watch {
        pub fn new(dir: &Path) -> io::Result<Watch> {
            let path = CString::new(dir.as_os_str().as_bytes()).map_err(|_| io::Error::from(io::ErrorKind::InvalidInput))?;
            // SAFETY: plain syscalls; the fd is closed on the error path and in Drop.
            unsafe {
                let fd = inotify_init1(IN_NONBLOCK | IN_CLOEXEC);
                if fd < 0 {
                    return Err(io::Error::last_os_error());
                }
                if inotify_add_watch(fd, path.as_ptr(), MASK) < 0 {
                    let e = io::Error::last_os_error();
                    close(fd);
                    return Err(e);
                }
                Ok(Watch(fd))
            }
        }

        pub fn fired(&mut self) -> bool {
            let mut buf = [0u8; 4096];
            // SAFETY: non-blocking read into a buffer of the stated length.
            unsafe { read(self.0, buf.as_mut_ptr().cast(), buf.len()) > 0 }
        }

        pub fn wait(&mut self) -> io::Result<()> {
            loop {
                let mut p = PollFd { fd: self.0, events: POLLIN, revents: 0 };
                // SAFETY: one pollfd of the stated count; -1 waits for the kernel.
                if unsafe { poll(&mut p, 1, -1) } < 0 {
                    let e = io::Error::last_os_error();
                    if e.kind() != io::ErrorKind::Interrupted {
                        return Err(e);
                    }
                }
                if self.fired() {
                    return Ok(());
                }
            }
        }

        pub fn wait_for(&mut self, ms: u32) -> io::Result<bool> {
            let mut p = PollFd { fd: self.0, events: POLLIN, revents: 0 };
            let timeout = c_int::try_from(ms).unwrap_or(c_int::MAX);
            // SAFETY: one pollfd of the stated count, bounded by `timeout` milliseconds.
            if unsafe { poll(&mut p, 1, timeout) } < 0 {
                let e = io::Error::last_os_error();
                return if e.kind() == io::ErrorKind::Interrupted { Ok(false) } else { Err(e) };
            }
            Ok(self.fired())
        }
    }

    impl Drop for Watch {
        fn drop(&mut self) {
            // SAFETY: the fd came from inotify_init1 and is closed once.
            unsafe { close(self.0) };
        }
    }
}

#[cfg(target_os = "macos")]
mod imp {
    use std::ffi::{CString, c_char, c_int, c_void};
    use std::io;
    use std::os::unix::ffi::OsStrExt;
    use std::path::Path;

    const O_EVTONLY: c_int = 0x8000;
    const EVFILT_VNODE: i16 = -4;
    const EV_ADD: u16 = 0x1;
    const EV_CLEAR: u16 = 0x20;
    // NOTE_DELETE | NOTE_WRITE | NOTE_EXTEND | NOTE_ATTRIB | NOTE_RENAME | NOTE_REVOKE (sys/event.h).
    const FFLAGS: u32 = 0x1 | 0x2 | 0x4 | 0x8 | 0x20 | 0x40;

    #[repr(C)]
    struct KEvent {
        ident: usize,
        filter: i16,
        flags: u16,
        fflags: u32,
        data: isize,
        udata: *mut c_void,
    }

    #[repr(C)]
    struct Timespec {
        sec: isize,
        nsec: isize,
    }

    unsafe extern "C" {
        fn kqueue() -> c_int;
        fn kevent(kq: c_int, changes: *const KEvent, nchanges: c_int, events: *mut KEvent, nevents: c_int, timeout: *const Timespec) -> c_int;
        fn open(path: *const c_char, flags: c_int, ...) -> c_int;
        fn close(fd: c_int) -> c_int;
    }

    pub struct Watch {
        kq: c_int,
        fds: Vec<c_int>,
    }

    impl Watch {
        fn add(&mut self, path: &Path) -> io::Result<()> {
            let c = CString::new(path.as_os_str().as_bytes()).map_err(|_| io::Error::from(io::ErrorKind::InvalidInput))?;
            // SAFETY: plain syscalls; every fd opened is kept in `fds` and closed in Drop.
            unsafe {
                let fd = open(c.as_ptr(), O_EVTONLY);
                if fd < 0 {
                    return Err(io::Error::last_os_error());
                }
                self.fds.push(fd);
                let ev = KEvent { ident: fd as usize, filter: EVFILT_VNODE, flags: EV_ADD | EV_CLEAR, fflags: FFLAGS, data: 0, udata: std::ptr::null_mut() };
                if kevent(self.kq, &ev, 1, std::ptr::null_mut(), 0, std::ptr::null()) < 0 {
                    return Err(io::Error::last_os_error());
                }
            }
            Ok(())
        }

        pub fn new(dir: &Path) -> io::Result<Watch> {
            // SAFETY: kqueue takes no argument; the descriptor is closed in Drop.
            let kq = unsafe { kqueue() };
            if kq < 0 {
                return Err(io::Error::last_os_error());
            }
            let mut w = Watch { kq, fds: Vec::new() };
            w.add(dir)?;
            for e in crate::dir::read_dir(dir)?.flatten() {
                if e.file_type().is_ok_and(|t| t.is_file()) {
                    w.add(&e.path())?;
                }
            }
            Ok(w)
        }

        pub fn fired(&mut self) -> bool {
            let mut out = KEvent { ident: 0, filter: 0, flags: 0, fflags: 0, data: 0, udata: std::ptr::null_mut() };
            let zero = Timespec { sec: 0, nsec: 0 };
            // SAFETY: one output slot of the stated size, a zero timeout: never blocks.
            unsafe { kevent(self.kq, std::ptr::null(), 0, &mut out, 1, &zero) > 0 }
        }

        pub fn wait(&mut self) -> io::Result<()> {
            let mut out = KEvent { ident: 0, filter: 0, flags: 0, fflags: 0, data: 0, udata: std::ptr::null_mut() };
            // SAFETY: one output slot; a null timeout waits for the kernel (EV_CLEAR re-arms).
            if unsafe { kevent(self.kq, std::ptr::null(), 0, &mut out, 1, std::ptr::null()) } < 0 {
                return Err(io::Error::last_os_error());
            }
            Ok(())
        }

        pub fn wait_for(&mut self, ms: u32) -> io::Result<bool> {
            let mut out = KEvent { ident: 0, filter: 0, flags: 0, fflags: 0, data: 0, udata: std::ptr::null_mut() };
            let bound = Timespec { sec: (ms / 1000) as isize, nsec: ((ms % 1000) * 1_000_000) as isize };
            // SAFETY: one output slot, a bounded timeout (EV_CLEAR re-arms).
            let n = unsafe { kevent(self.kq, std::ptr::null(), 0, &mut out, 1, &bound) };
            if n < 0 {
                return Err(io::Error::last_os_error());
            }
            Ok(n > 0)
        }
    }

    impl Drop for Watch {
        fn drop(&mut self) {
            // SAFETY: every descriptor here was opened by this Watch and is closed once.
            unsafe {
                for fd in &self.fds {
                    close(*fd);
                }
                close(self.kq);
            }
        }
    }
}

#[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
mod imp {
    use std::io;
    use std::path::Path;

    pub struct Watch;

    impl Watch {
        pub fn new(_dir: &Path) -> io::Result<Watch> {
            Err(io::Error::from(io::ErrorKind::Unsupported))
        }

        pub fn fired(&mut self) -> bool {
            true
        }

        pub fn wait(&mut self) -> io::Result<()> {
            Err(io::Error::from(io::ErrorKind::Unsupported))
        }

        pub fn wait_for(&mut self, _ms: u32) -> io::Result<bool> {
            Err(io::Error::from(io::ErrorKind::Unsupported))
        }
    }
}
