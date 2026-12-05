//! Windows: kernel32 declared by hand (signatures from processthreadsapi.h and psapi.h).

use std::ffi::c_void;

type Handle = *mut c_void;

const PROCESS_TERMINATE: u32 = 0x0001;
const PROCESS_QUERY_INFORMATION: u32 = 0x0400;
const SYNCHRONIZE: u32 = 0x0010_0000;
const STILL_ACTIVE: u32 = 259;
const ERROR_INVALID_PARAMETER: u32 = 87;
const ERROR_PIPE_BUSY: i32 = 231;
/// libuv's wait for a busy pipe instance (`pipe_connect_thread_proc`).
const PIPE_BUSY_WAIT_MS: u32 = 30_000;

#[repr(C)]
#[derive(Default)]
struct ProcessMemoryCounters {
    cb: u32,
    page_fault_count: u32,
    peak_working_set_size: usize,
    working_set_size: usize,
    quota_peak_paged_pool_usage: usize,
    quota_paged_pool_usage: usize,
    quota_peak_non_paged_pool_usage: usize,
    quota_non_paged_pool_usage: usize,
    pagefile_usage: usize,
    peak_pagefile_usage: usize,
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn OpenProcess(access: u32, inherit: i32, pid: u32) -> Handle;
    fn GetExitCodeProcess(process: Handle, code: *mut u32) -> i32;
    fn CloseHandle(handle: Handle) -> i32;
    fn GetLastError() -> u32;
    fn GetCurrentProcess() -> Handle;
    fn K32GetProcessMemoryInfo(process: Handle, counters: *mut ProcessMemoryCounters, cb: u32) -> i32;
    fn WaitNamedPipeW(name: *const u16, timeout_ms: u32) -> i32;
    fn WaitForSingleObject(handle: Handle, timeout_ms: u32) -> u32;
    fn GetProcessTimes(process: Handle, creation: *mut FileTime, exit: *mut FileTime, kernel: *mut FileTime, user: *mut FileTime) -> i32;
}

#[repr(C)]
#[derive(Default)]
struct FileTime {
    low: u32,
    high: u32,
}

impl FileTime {
    /// FILETIME counts 100-nanosecond intervals.
    fn ms(&self) -> u64 {
        ((u64::from(self.high) << 32) | u64::from(self.low)) / 10_000
    }
}

/// Peak working set, peak committed private memory and CPU time (kernel + user) of a child,
/// read through its own process handle (psapi `GetProcessMemoryInfo`, `GetProcessTimes`).
pub fn child_usage(child: &std::process::Child) -> Option<crate::Usage> {
    use std::os::windows::io::AsRawHandle;
    let h = child.as_raw_handle() as Handle;
    let mut c = ProcessMemoryCounters { cb: size_of::<ProcessMemoryCounters>() as u32, ..Default::default() };
    let (mut creation, mut exit, mut kernel, mut user) = (FileTime::default(), FileTime::default(), FileTime::default(), FileTime::default());
    // SAFETY: the handle belongs to `child`, alive for the call; both structs are the documented
    // layouts and `cb` says the counters' size.
    let ok = unsafe { K32GetProcessMemoryInfo(h, &mut c, c.cb) != 0 && GetProcessTimes(h, &mut creation, &mut exit, &mut kernel, &mut user) != 0 };
    ok.then(|| crate::Usage { peak_working_set: c.peak_working_set_size as u64, working_set: c.working_set_size as u64, peak_private: c.peak_pagefile_usage as u64, cpu_ms: kernel.ms() + user.ms() })
}

/// libuv's `uv_kill(pid, 0)`: the same access mask, ESRCH only for ERROR_INVALID_PARAMETER or an
/// exit code other than STILL_ACTIVE. Access denied means the process exists: not dead.
pub fn pid_is_dead(pid: u32) -> bool {
    // SAFETY: plain Win32 calls; the handle is closed on every path that opened it.
    unsafe {
        let h = OpenProcess(PROCESS_TERMINATE | PROCESS_QUERY_INFORMATION | SYNCHRONIZE, 0, pid);
        if h.is_null() {
            return GetLastError() == ERROR_INVALID_PARAMETER;
        }
        let mut code = 0u32;
        let ok = GetExitCodeProcess(h, &mut code);
        CloseHandle(h);
        ok != 0 && code != STILL_ACTIVE
    }
}

pub fn own_peak_memory() -> Option<(u64, u64)> {
    let mut c = ProcessMemoryCounters { cb: size_of::<ProcessMemoryCounters>() as u32, ..Default::default() };
    // SAFETY: the struct is the documented PROCESS_MEMORY_COUNTERS layout and `cb` says its size.
    let ok = unsafe { K32GetProcessMemoryInfo(GetCurrentProcess(), &mut c, c.cb) };
    (ok != 0).then_some((c.peak_pagefile_usage as u64, c.peak_working_set_size as u64))
}

/// libuv's `uv_pipe_connect` for a client: open the pipe for reading and writing; when every
/// instance is busy, ask the KERNEL to wake us when one frees (`WaitNamedPipeW`, 30 s, the same
/// bound as libuv) and try again. A missing pipe is the open's own error (ENOENT), at once.
pub fn connect_pipe(name: &str) -> std::io::Result<std::fs::File> {
    let wide: Vec<u16> = name.encode_utf16().chain(std::iter::once(0)).collect();
    loop {
        match std::fs::OpenOptions::new().read(true).write(true).open(name) {
            Err(e) if e.raw_os_error() == Some(ERROR_PIPE_BUSY) => {
                // SAFETY: `wide` is a NUL-terminated UTF-16 string that outlives the call.
                if unsafe { WaitNamedPipeW(wide.as_ptr(), PIPE_BUSY_WAIT_MS) } == 0 {
                    return Err(std::io::Error::last_os_error());
                }
            }
            other => return other,
        }
    }
}
const WAIT_OBJECT_0: u32 = 0;

/// Waits for `child` to exit, at most `ms` milliseconds, through the KERNEL (the process handle
/// is signalled at exit): true when it exited, false when the bound passed first.
pub fn wait_child(child: &std::process::Child, ms: u32) -> bool {
    use std::os::windows::io::AsRawHandle;
    // SAFETY: the handle belongs to `child`, which outlives the call; waiting does not close it.
    unsafe { WaitForSingleObject(child.as_raw_handle(), ms) == WAIT_OBJECT_0 }
}
