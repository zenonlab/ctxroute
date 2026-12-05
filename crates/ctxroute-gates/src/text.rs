//! G5: every tracked text file is ASCII (English project, no em dash, no emoji badge), except the
//! declared wire files that carry the on-disk format shared with Node (decision D11).
//! G6: no machine address in any tracked file: real IPv4 addresses (stricter than the shared fleet-IP
//! gate: ANY address outside loopback and documentation) and account paths with a real-looking name.
//! E-mails, the fleet's private word list and the account name are the SHARED gates' (`assay gates`,
//! run by tools/ci-probe.sh before anything is published): never a second copy of their rules here.
//! The needles below are built from escapes or split strings so this file never accuses itself.

use crate::report::Report;
use crate::workspace::SrcFile;

/// Files allowed to hold non-ASCII text, each with its declared reason. A dead entry is red.
pub const WIRE_FILES: &[(&str, &str)] = &[];

/// Why an IPv4 address written in a tracked file is nobody's address. A closed list: a free
/// exception is refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IpKind {
    /// One side of a range boundary that a classification rule is probed on.
    RangeBoundary,
    /// The default value of a setting the operator may override, documented beside it.
    DeclaredDefault,
}

/// The addresses ONE file may hold, as octets (so this file never accuses itself). An address
/// of the list that the file no longer holds is red: a dead exception hides the next real one.
pub struct IpException {
    pub file: &'static str,
    pub kind: IpKind,
    pub addresses: &'static [[u8; 4]],
    pub reason: &'static str,
}

pub const IP_EXCEPTIONS: &[IpException] = &[IpException {
    file: "crates/ctxroute-paths/tests/node_differential.rs",
    kind: IpKind::RangeBoundary,
    addresses: &[
        [10, 0, 0, 1], [11, 0, 0, 1], [126, 0, 0, 1], [172, 15, 0, 1], [172, 16, 0, 1], [172, 31, 255, 255], [172, 32, 0, 1],
        [192, 168, 1, 1], [192, 169, 0, 1], [169, 254, 1, 1], [169, 253, 0, 1],
    ],
    reason: "the listening-host exposure rule is probed on each side of the loopback, RFC 1918 and link-local boundaries",
}, IpException {
    file: "service/install-windows.ps1",
    kind: IpKind::DeclaredDefault,
    addresses: &[[10, 87, 87, 1]],
    reason: "the loopback adapter's default address (RFC 1918, /32, no gateway), a parameter an operator who chose another overrides",
}];

pub fn check_ascii(texts: &[SrcFile]) -> Report {
    let mut r = Report::new("G5 English text (ASCII)", "file(s)");
    for f in texts {
        r.examined += 1;
        if WIRE_FILES.iter().any(|(p, _)| *p == f.rel) {
            continue;
        }
        for (n, line) in f.text.lines().enumerate() {
            if let Some(c) = line.chars().find(|c| !c.is_ascii()) {
                let what = if c == '\u{2014}' { "em dash".to_string() } else { format!("U+{:04X}", c as u32) };
                r.violations.push(format!("{}:{}: {what} outside a declared wire file", f.rel, n + 1));
            }
        }
    }
    for (path, _) in WIRE_FILES {
        if !texts.iter().any(|f| f.rel == *path) {
            r.violations.push(format!("wire file {path} is declared but absent"));
        }
    }
    r
}

pub fn check_personal(texts: &[SrcFile]) -> Report {
    check_personal_with(texts, IP_EXCEPTIONS)
}

pub fn check_personal_with(texts: &[SrcFile], exceptions: &[IpException]) -> Report {
    let dotted = |a: &[u8; 4]| format!("{}.{}.{}.{}", a[0], a[1], a[2], a[3]);
    let mut seen = vec![false; exceptions.iter().map(|e| e.addresses.len()).sum::<usize>()];
    let mut r = Report::new("G6 no machine address", "file(s)");
    r.note = Some("e-mails, private words, account name: `assay gates` (tools/ci-probe.sh)".to_string());
    for f in texts {
        r.examined += 1;
        for (n, line) in f.text.lines().enumerate() {
            let at = format!("{}:{}", f.rel, n + 1);
            for ip in ipv4s(line) {
                let mut slot = 0;
                let mut declared = false;
                for e in exceptions {
                    for a in e.addresses {
                        if e.file == f.rel && dotted(a) == ip {
                            seen[slot] = true;
                            declared = true;
                        }
                        slot += 1;
                    }
                }
                if !declared {
                    r.violations.push(format!("{at}: IPv4 address {ip}"));
                }
            }
            if let Some(path) = account_path(line) {
                r.violations.push(format!("{at}: account path {path}"));
            }
        }
    }
    let mut slot = 0;
    for e in exceptions {
        for a in e.addresses {
            if !seen[slot] {
                r.violations.push(format!("{}: dead {:?} exception for {} (the file no longer holds it): remove it", e.file, e.kind, dotted(a)));
            }
            slot += 1;
        }
    }
    r
}

fn ipv4s(line: &str) -> Vec<String> {
    let mut found = Vec::new();
    let bytes = line.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        let starts = bytes[i].is_ascii_digit() && (i == 0 || !(bytes[i - 1].is_ascii_digit() || bytes[i - 1] == b'.'));
        if !starts {
            i += 1;
            continue;
        }
        let end = i + bytes[i..].iter().take_while(|b| b.is_ascii_digit() || **b == b'.').count();
        let cand = &line[i..end];
        let parts: Vec<&str> = cand.split('.').collect();
        let valid = parts.len() == 4 && parts.iter().all(|p| !p.is_empty() && p.len() <= 3 && p.parse::<u16>().is_ok_and(|v| v <= 255));
        if valid && !documentation_ip(&parts) {
            found.push(cand.to_string());
        }
        i = end;
    }
    found
}

/// Loopback, unspecified, broadcast and the three documentation ranges of RFC 5737.
fn documentation_ip(p: &[&str]) -> bool {
    p[0] == "127"
        || p.iter().all(|x| *x == "0")
        || p.iter().all(|x| *x == "255")
        || (p[0] == "192" && p[1] == "0" && p[2] == "2")
        || (p[0] == "198" && p[1] == "51" && p[2] == "100")
        || (p[0] == "203" && p[1] == "0" && p[2] == "113")
}

/// `<sep>Users<sep><name>` or `/home/<name>` with a real-looking name (placeholders in angle
/// brackets, `Public`, `Default`, the CI account `runner` and the units' `CHANGE_ME` marker, which
/// the installers substitute, are generic).
fn account_path(line: &str) -> Option<String> {
    let generic = ["Public", "Default", "runner", "CHANGE_ME"];
    for dir in ["Users", "home"] {
        for (at, _) in line.match_indices(dir) {
            let before = line[..at].chars().next_back();
            let rest = &line[at + dir.len()..];
            let mut it = rest.chars();
            let sep = it.next();
            let seps_ok = matches!(before, Some('/' | '\\')) && matches!(sep, Some('/' | '\\'));
            let name: String = it.take_while(|c| c.is_ascii_alphanumeric() || "._-".contains(*c)).collect();
            if seps_ok && !name.is_empty() && !generic.contains(&name.as_str()) {
                return Some(format!("{dir}/{name}"));
            }
        }
    }
    None
}
