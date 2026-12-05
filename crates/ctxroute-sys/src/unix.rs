//! Linux and macOS: libc declared by hand (signal.h). ESRCH is 3 on both.

const ESRCH: i32 = 3;

unsafe extern "C" {
    fn kill(pid: i32, sig: i32) -> i32;
    #[cfg(target_os = "linux")]
    fn sysconf(name: i32) -> std::ffi::c_long;
}

/// Linux `_SC_CLK_TCK` (unistd.h, glibc and musl): the unit of utime and stime in /proc.
#[cfg(target_os = "linux")]
const SC_CLK_TCK: i32 = 2;

/// Peak resident memory and CPU time of a LIVE child, from /proc (VmHWM; utime + stime).
#[cfg(target_os = "linux")]
pub fn linux_child_usage(pid: u32) -> Option<crate::Usage> {
    let status = std::fs::read_to_string(format!("/proc/{pid}/status")).ok()?;
    let kib = |key: &str| status.lines().find_map(|l| l.strip_prefix(key)?.trim().strip_suffix("kB")?.trim().parse::<u64>().ok());
    let stat = std::fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    // The command name may hold spaces: fields are counted after its closing parenthesis.
    let fields: Vec<&str> = stat.get(stat.rfind(')')? + 2..)?.split(' ').collect();
    let ticks = fields.get(11)?.parse::<u64>().ok()? + fields.get(12)?.parse::<u64>().ok()?;
    // SAFETY: sysconf reads a constant of the C library; no pointer is passed.
    let hz = u64::try_from(unsafe { sysconf(SC_CLK_TCK) }).ok().filter(|h| *h > 0)?;
    Some(crate::Usage { peak_working_set: kib("VmHWM:")? * 1024, working_set: kib("VmRSS:")? * 1024, peak_private: kib("VmPeak:")? * 1024, cpu_ms: ticks * 1000 / hz })
}

/// `kill(pid, 0)` failing with ESRCH. A pid beyond i32 cannot be asked: not provably dead.
pub fn pid_is_dead(pid: u32) -> bool {
    let Ok(pid) = i32::try_from(pid) else { return false };
    // SAFETY: signal 0 sends nothing; it only asks the kernel whether the pid exists.
    let rc = unsafe { kill(pid, 0) };
    rc == -1 && std::io::Error::last_os_error().raw_os_error() == Some(ESRCH)
}

/// Linux: peak resident set (VmHWM) and peak virtual size (VmPeak) from /proc/self/status.
/// The committed-memory half is VmPeak, an upper bound, said so in G12's report.
#[cfg(target_os = "linux")]
pub fn linux_peak_memory() -> Option<(u64, u64)> {
    let status = std::fs::read_to_string("/proc/self/status").ok()?;
    let kib = |key: &str| {
        status.lines().find_map(|l| l.strip_prefix(key)?.trim().strip_suffix("kB")?.trim().parse::<u64>().ok())
    };
    Some((kib("VmPeak:")? * 1024, kib("VmHWM:")? * 1024))
}
