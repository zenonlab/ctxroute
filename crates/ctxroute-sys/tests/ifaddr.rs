//! This machine's interface addresses, on every OS the CI runs (G13): the loopback is up
//! everywhere, so it must be listed; and the IPv6 text is libuv's (BIND `inet_ntop`), checked on
//! fixed vectors including its IPv4-tail forms.

use ctxroute_sys::ifaddr::{group_by_name, ipv6_text, local_addresses};

/// Linux's `getifaddrs` interleaves names (every IPv4 address, then every IPv6 one); Node groups
/// them by interface in first-seen order (measured on a Linux runner 2026-11-27).
#[test]
fn addresses_are_grouped_by_interface_as_node_does() {
    let p = |n: &str, a: &str| (n.to_string(), a.to_string());
    let raw = vec![p("lo", "127.0.0.1"), p("eth0", "192.0.2.10"), p("lo", "::1"), p("eth0", "fe80::1")];
    assert_eq!(group_by_name(raw), vec![p("lo", "127.0.0.1"), p("lo", "::1"), p("eth0", "192.0.2.10"), p("eth0", "fe80::1")]);
}

fn v6(words: [u16; 8]) -> String {
    let mut b = [0u8; 16];
    for (i, w) in words.iter().enumerate() {
        b[2 * i..2 * i + 2].copy_from_slice(&w.to_be_bytes());
    }
    ipv6_text(&b)
}

#[test]
fn the_loopback_is_listed() {
    let all = local_addresses().expect("assert: the OS answers");
    assert!(all.iter().any(|(_, a)| a == "127.0.0.1"), "assert: 127.0.0.1 is up: {all:?}");
}

#[test]
fn ipv6_text_is_libuvs() {
    assert_eq!(v6([0, 0, 0, 0, 0, 0, 0, 1]), "::1");
    assert_eq!(v6([0; 8]), "::");
    assert_eq!(v6([0xfe80, 0, 0, 0, 0x1234, 0x5678, 0x9abc, 0xdef0]), "fe80::1234:5678:9abc:def0");
    assert_eq!(v6([0x2001, 0xdb8, 0, 0, 1, 0, 0, 1]), "2001:db8::1:0:0:1");
    assert_eq!(v6([0x2001, 0xdb8, 0, 1, 1, 1, 1, 1]), "2001:db8:0:1:1:1:1:1");
    assert_eq!(v6([0, 0, 0, 0, 0, 0xffff, 0xc000, 0x0201]), "::ffff:192.0.2.1");
    assert_eq!(v6([0, 0, 0, 0, 0, 0, 0xc000, 0x0201]), "::192.0.2.1");
    assert_eq!(v6([1, 0, 0, 2, 0, 0, 0, 3]), "1:0:0:2::3");
}
