//! This machine's interface addresses, as Node's `os.networkInterfaces()` lists them (libuv's
//! `uv_interface_addresses`): only interfaces that are UP (Windows: `OperStatus == IfOperStatusUp`
//! with a unicast address; Unix: `IFF_UP` and `IFF_RUNNING`), only IPv4 and IPv6, grouped by
//! interface NAME in first-seen order (Node builds an object keyed by name), each address in the
//! order the OS returned it, written as libuv writes it (`inet_ntop`).
//! - Windows: `GetAdaptersAddresses(AF_UNSPEC, SKIP_ANYCAST | SKIP_MULTICAST | SKIP_DNS_SERVER)`
//!   (iphlpapi, Microsoft Learn), grown while it answers ERROR_BUFFER_OVERFLOW, as libuv does.
//! - Unix: `getifaddrs` / `freeifaddrs` (POSIX ifaddrs.h); the family byte sits after `sa_len` on
//!   macOS (BSD sockaddr) and at offset 0 on Linux.
//! WARNING: `None` means the OS could not be asked; the caller says "unmeasured", never "absent".

/// `(interface name, address text)` in Node's order, or `None` when the OS refused.
pub fn local_addresses() -> Option<Vec<(String, String)>> {
    imp::list().map(group_by_name)
}

/// Node's grouping: an object keyed by interface name, names in first-seen order, each name's
/// addresses in the OS order. WARNING: done HERE, for every OS: `getifaddrs` interleaves names
/// (Linux lists every IPv4 address, then every IPv6 one), so a raw list diverged from Node on a
/// Linux runner (2026-11-27); Windows already answers per adapter, where this changes nothing.
pub fn group_by_name(raw: Vec<(String, String)>) -> Vec<(String, String)> {
    let mut first_seen: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    let mut keyed: Vec<(usize, usize, (String, String))> = Vec::with_capacity(raw.len());
    for (at, pair) in raw.into_iter().enumerate() {
        let next = first_seen.len();
        let group = *first_seen.entry(pair.0.clone()).or_insert(next);
        keyed.push((group, at, pair));
    }
    keyed.sort_by_key(|(group, at, _)| (*group, *at));
    keyed.into_iter().map(|(_, _, pair)| pair).collect()
}

/// `inet_ntop(AF_INET6)` as libuv (BIND) writes it: the longest run (first on a tie) of two or
/// more zero words becomes `::`; `::a.b.c.d`, `::ffff:a.b.c.d` and the ISATAP-less 7-word form
/// keep their IPv4 tail.
pub fn ipv6_text(b: &[u8; 16]) -> String {
    let w: Vec<u16> = (0..8).map(|i| u16::from_be_bytes([b[2 * i], b[2 * i + 1]])).collect();
    let (mut best, mut cur): ((usize, usize), Option<(usize, usize)>) = ((0, 0), None);
    for (i, x) in w.iter().enumerate() {
        cur = if *x == 0 { Some(cur.map_or((i, 1), |(s, l)| (s, l + 1))) } else { None };
        if let Some((s, l)) = cur.filter(|c| c.1 > best.1) {
            best = (s, l);
        }
    }
    let (base, len) = if best.1 >= 2 { best } else { (usize::MAX, 0) };
    let mut out = String::new();
    let mut i = 0;
    while i < 8 {
        if i == base {
            out.push(':');
            i += len;
            if i == 8 {
                out.push(':');
            }
            continue;
        }
        if i != 0 {
            out.push(':');
        }
        if i == 6 && base == 0 && (len == 6 || (len == 7 && w[7] != 1) || (len == 5 && w[5] == 0xffff)) {
            out.push_str(&format!("{}.{}.{}.{}", b[12], b[13], b[14], b[15]));
            break;
        }
        out.push_str(&format!("{:x}", w[i]));
        i += 1;
    }
    out
}

fn ipv4_text(b: &[u8]) -> String {
    format!("{}.{}.{}.{}", b[0], b[1], b[2], b[3])
}

#[cfg(windows)]
mod imp {
    use std::ffi::c_void;

    const AF_UNSPEC: u32 = 0;
    const AF_INET: u16 = 2;
    const AF_INET6: u16 = 23;
    const FLAGS: u32 = 0x2 | 0x4 | 0x8;
    const ERROR_BUFFER_OVERFLOW: u32 = 111;
    const OPER_UP: u32 = 1;

    #[repr(C, align(8))]
    struct Adapter {
        length: u32,
        if_index: u32,
        next: *const Adapter,
        adapter_name: *const u8,
        first_unicast: *const Unicast,
        first_anycast: *const c_void,
        first_multicast: *const c_void,
        first_dns: *const c_void,
        dns_suffix: *const u16,
        description: *const u16,
        friendly_name: *const u16,
        physical: [u8; 8],
        physical_length: u32,
        flags: u32,
        mtu: u32,
        if_type: u32,
        oper_status: u32,
    }

    #[repr(C, align(8))]
    struct Unicast {
        length: u32,
        flags: u32,
        next: *const Unicast,
        sockaddr: *const u8,
        sockaddr_length: i32,
    }

    #[link(name = "iphlpapi")]
    unsafe extern "system" {
        fn GetAdaptersAddresses(family: u32, flags: u32, reserved: *mut c_void, out: *mut Adapter, size: *mut u32) -> u32;
    }

    fn wide(p: *const u16) -> String {
        let mut units = Vec::new();
        let mut k = 0;
        // SAFETY: a NUL-terminated UTF-16 string owned by the adapter buffer, read up to its NUL.
        unsafe {
            while !p.is_null() && *p.add(k) != 0 {
                units.push(*p.add(k));
                k += 1;
            }
        }
        String::from_utf16_lossy(&units)
    }

    pub fn list() -> Option<Vec<(String, String)>> {
        let mut size: u32 = 16 * 1024;
        let mut buf: Vec<u64>;
        loop {
            buf = vec![0u64; (size as usize).div_ceil(8)];
            // SAFETY: `buf` is 8-aligned and `size` bytes long, as the call is told.
            let r = unsafe { GetAdaptersAddresses(AF_UNSPEC, FLAGS, std::ptr::null_mut(), buf.as_mut_ptr().cast(), &mut size) };
            match r {
                0 => break,
                ERROR_BUFFER_OVERFLOW => continue,
                _ => return None,
            }
        }
        let mut out = Vec::new();
        let mut a = buf.as_ptr().cast::<Adapter>();
        // SAFETY: the linked lists live inside `buf`, filled by the OS; every pointer is either
        // null or points into it, and `buf` outlives this walk.
        unsafe {
            while !a.is_null() {
                let ad = &*a;
                if ad.oper_status == OPER_UP && !ad.first_unicast.is_null() {
                    let name = wide(ad.friendly_name);
                    let mut u = ad.first_unicast;
                    while !u.is_null() {
                        let sa = (*u).sockaddr;
                        let family = u16::from_le_bytes([*sa, *sa.add(1)]);
                        if family == AF_INET {
                            out.push((name.clone(), super::ipv4_text(std::slice::from_raw_parts(sa.add(4), 4))));
                        } else if family == AF_INET6 {
                            let mut b = [0u8; 16];
                            b.copy_from_slice(std::slice::from_raw_parts(sa.add(8), 16));
                            out.push((name.clone(), super::ipv6_text(&b)));
                        }
                        u = (*u).next;
                    }
                }
                a = ad.next;
            }
        }
        Some(out)
    }
}

#[cfg(unix)]
mod imp {
    use std::ffi::{CStr, c_char, c_int, c_uint, c_void};

    const IFF_UP: c_uint = 0x1;
    const IFF_RUNNING: c_uint = 0x40;
    const AF_INET: u8 = 2;
    #[cfg(target_os = "macos")]
    const AF_INET6: u8 = 30;
    #[cfg(not(target_os = "macos"))]
    const AF_INET6: u8 = 10;

    #[repr(C)]
    struct IfAddrs {
        next: *mut IfAddrs,
        name: *const c_char,
        flags: c_uint,
        addr: *const u8,
        netmask: *const c_void,
        dst: *const c_void,
        data: *mut c_void,
    }

    unsafe extern "C" {
        fn getifaddrs(out: *mut *mut IfAddrs) -> c_int;
        fn freeifaddrs(list: *mut IfAddrs);
    }

    pub fn list() -> Option<Vec<(String, String)>> {
        let mut head: *mut IfAddrs = std::ptr::null_mut();
        // SAFETY: getifaddrs fills `head` with a list freed below by freeifaddrs.
        if unsafe { getifaddrs(&mut head) } != 0 {
            return None;
        }
        let mut out = Vec::new();
        let mut p = head;
        // SAFETY: walking the OS-owned list until its null end, before it is freed once.
        unsafe {
            while !p.is_null() {
                let e = &*p;
                let up = e.flags & IFF_UP != 0 && e.flags & IFF_RUNNING != 0;
                if up && !e.addr.is_null() {
                    let family = if cfg!(target_os = "macos") { *e.addr.add(1) } else { *e.addr };
                    let name = CStr::from_ptr(e.name).to_string_lossy().into_owned();
                    if family == AF_INET {
                        out.push((name, super::ipv4_text(std::slice::from_raw_parts(e.addr.add(4), 4))));
                    } else if family == AF_INET6 {
                        let mut b = [0u8; 16];
                        b.copy_from_slice(std::slice::from_raw_parts(e.addr.add(8), 16));
                        out.push((name, super::ipv6_text(&b)));
                    }
                }
                p = e.next;
            }
            freeifaddrs(head);
        }
        Some(out)
    }
}

#[cfg(not(any(windows, unix)))]
mod imp {
    pub fn list() -> Option<Vec<(String, String)>> {
        None
    }
}
