//! The win32 rule of Node's path module: UNC and device roots, reserved device names, drive-
//! relative resolution.

use ctxroute_jsvalue::JsStr;

use super::*;

/// The root of a win32 path that starts with a separator: `(device, rootEnd, j)` where `j` is
/// how far the UNC scan reached, or `None` when the path is not UNC-shaped.
fn unc_scan(path: &[u16]) -> Option<(Vec<u16>, usize, Vec<u16>, usize)> {
    let len = path.len();
    let mut j = 2;
    let mut last = j;
    while j < len && !is_sep(path[j]) {
        j += 1;
    }
    if !(j < len && j != last) {
        return None;
    }
    let first_part = path[last..j].to_vec();
    last = j;
    while j < len && is_sep(path[j]) {
        j += 1;
    }
    if !(j < len && j != last) {
        return None;
    }
    last = j;
    while j < len && !is_sep(path[j]) {
        j += 1;
    }
    if j == len || j != last {
        return Some((first_part, last, path[last..j].to_vec(), j));
    }
    None
}

pub fn win32_normalize(path: &JsStr) -> JsStr {
    JsStr::from_units(win32_normalize_units(path.units()))
}

fn win32_normalize_units(path: &[u16]) -> Vec<u16> {
    let len = path.len();
    if len == 0 {
        return u(".");
    }
    let mut root_end = 0;
    let mut device: Option<Vec<u16>> = None;
    let mut is_absolute = false;
    let code = path[0];
    if len == 1 {
        return if is_posix_sep(code) { u("\\") } else { path.to_vec() };
    }
    if is_sep(code) {
        is_absolute = true;
        if is_sep(path[1]) {
            if let Some((first, last, second, j)) = unc_scan(path) {
                if first == u(".") || first == u("?") {
                    let mut d = u("\\\\");
                    d.extend(&first);
                    device = Some(d);
                    root_end = 4;
                    let colon = index_of(path, COLON, 0);
                    let end = colon.map_or(0, |c| c + 1);
                    let possible: Vec<u16> = if end > 4 { path[4..end].to_vec() } else { Vec::new() };
                    let pl = possible.len();
                    let colon_in_possible = if pl == 0 { None } else { Some(pl - 1) };
                    if is_reserved(&possible, colon_in_possible) {
                        let mut d = u("\\\\?\\");
                        d.extend(&possible);
                        device = Some(d);
                        root_end = 4 + pl;
                    }
                } else if j == len {
                    let mut out = u("\\\\");
                    out.extend(&first);
                    out.push(BACKSLASH);
                    out.extend(&path[last..]);
                    out.push(BACKSLASH);
                    return out;
                } else {
                    let mut d = u("\\\\");
                    d.extend(&first);
                    d.push(BACKSLASH);
                    d.extend(&second);
                    device = Some(d);
                    root_end = j;
                }
            }
        } else {
            root_end = 1;
        }
    } else if let Some(colon) = index_of(path, COLON, 0).filter(|c| *c > 0) {
        if is_device_root(code) && colon == 1 {
            device = Some(path[..2].to_vec());
            root_end = 2;
            if len > 2 && is_sep(path[2]) {
                is_absolute = true;
                root_end = 3;
            }
        } else if is_reserved(path, Some(colon)) {
            device = Some(path[..colon + 1].to_vec());
            root_end = colon + 1;
        }
    }
    let mut tail = if root_end < len { normalize_string(&path[root_end..], !is_absolute, BACKSLASH, is_sep) } else { Vec::new() };
    if tail.is_empty() && !is_absolute {
        tail = u(".");
    }
    if !tail.is_empty() && is_sep(path[len - 1]) {
        tail.push(BACKSLASH);
    }
    let dot_tail = |tail: &[u16]| {
        let mut out = u(".\\");
        out.extend_from_slice(tail);
        out
    };
    if !is_absolute && device.is_none() && path.contains(&COLON) {
        if tail.len() >= 2 && is_device_root(tail[0]) && tail[1] == COLON {
            return dot_tail(&tail);
        }
        let mut index = index_of(path, COLON, 0);
        while let Some(i) = index {
            if i == len - 1 || is_sep(path[i + 1]) {
                return dot_tail(&tail);
            }
            index = index_of(path, COLON, i + 1);
        }
    }
    if is_reserved(path, index_of(path, COLON, 0)) {
        let mut out = u(".\\");
        out.extend(device.as_deref().unwrap_or(&[]));
        out.extend(&tail);
        return out;
    }
    match device {
        None => {
            if is_absolute {
                let mut out = u("\\");
                out.extend(&tail);
                out
            } else {
                tail
            }
        }
        Some(mut d) => {
            if is_absolute {
                d.push(BACKSLASH);
            }
            d.extend(&tail);
            d
        }
    }
}

pub fn win32_join(args: &[&JsStr]) -> JsStr {
    let parts: Vec<&[u16]> = args.iter().map(|a| a.units()).filter(|a| !a.is_empty()).collect();
    if parts.is_empty() {
        return ".".into();
    }
    let first = parts[0];
    let mut joined: Vec<u16> = parts.join(&BACKSLASH);
    let mut needs_replace = true;
    let mut slash_count = 0;
    if is_sep(first[0]) {
        slash_count += 1;
        if first.len() > 1 && is_sep(first[1]) {
            slash_count += 1;
            if first.len() > 2 {
                if is_sep(first[2]) {
                    slash_count += 1;
                } else {
                    needs_replace = false;
                }
            }
        }
    }
    if needs_replace {
        while slash_count < joined.len() && is_sep(joined[slash_count]) {
            slash_count += 1;
        }
        if slash_count >= 2 {
            let mut out = u("\\");
            out.extend(&joined[slash_count..]);
            joined = out;
        }
    }
    let reserved_part = joined.split(|c| *c == BACKSLASH).filter(|p| !p.is_empty()).any(|p| index_of(p, COLON, 0).is_some_and(|c| is_reserved(p, Some(c))));
    if reserved_part {
        return JsStr::from_units(joined.iter().map(|c| if *c == SLASH { BACKSLASH } else { *c }).collect());
    }
    JsStr::from_units(win32_normalize_units(&joined))
}

/// `path.win32.resolve(...args)` with the working directory and the per-drive `=X:` variables
/// injected.
pub fn win32_resolve(args: &[&JsStr], cwd: &JsStr, drive_cwd: &dyn Fn(&JsStr) -> Option<JsStr>) -> JsStr {
    let mut resolved_device: Vec<u16> = Vec::new();
    let mut resolved_tail: Vec<u16> = Vec::new();
    let mut resolved_absolute = false;
    let mut i = args.len() as i64 - 1;
    while i >= -1 {
        let path: Vec<u16>;
        if i >= 0 {
            path = args[i as usize].units().to_vec();
            if path.is_empty() {
                i -= 1;
                continue;
            }
        } else if resolved_device.is_empty() {
            let c = cwd.units().to_vec();
            let only_dot = args.len() == 1 && (args[0].is_empty() || *args[0] == JsStr::from("."));
            if args.is_empty() || (only_dot && c.first().is_some_and(|x| is_sep(*x))) {
                // Node rewrites forward slashes only when it does not run on Windows.
                let c = if cfg!(windows) { c } else { c.iter().map(|x| if *x == SLASH { BACKSLASH } else { *x }).collect() };
                return JsStr::from_units(c);
            }
            path = c;
        } else {
            let candidate = drive_cwd(&JsStr::from_units(resolved_device.clone())).map(|p| p.units().to_vec()).unwrap_or_else(|| cwd.units().to_vec());
            let mismatch = lower_ascii(&candidate[..candidate.len().min(2)]) != lower_ascii(&resolved_device) && candidate.get(2) == Some(&BACKSLASH);
            path = if mismatch {
                let mut p = resolved_device.clone();
                p.push(BACKSLASH);
                p
            } else {
                candidate
            };
        }
        let len = path.len();
        let mut root_end = 0;
        let mut device: Vec<u16> = Vec::new();
        let mut is_absolute = false;
        let code = path[0];
        if len == 1 {
            if is_sep(code) {
                root_end = 1;
                is_absolute = true;
            }
        } else if is_sep(code) {
            is_absolute = true;
            if is_sep(path[1]) {
                if let Some((first, _last, second, j)) = unc_scan(&path) {
                    if first != u(".") && first != u("?") {
                        device = u("\\\\");
                        device.extend(&first);
                        device.push(BACKSLASH);
                        device.extend(&second);
                        root_end = j;
                    } else {
                        device = u("\\\\");
                        device.extend(&first);
                        root_end = 4;
                    }
                }
            } else {
                root_end = 1;
            }
        } else if is_device_root(code) && path[1] == COLON {
            device = path[..2].to_vec();
            root_end = 2;
            if len > 2 && is_sep(path[2]) {
                is_absolute = true;
                root_end = 3;
            }
        }
        if !device.is_empty() {
            if !resolved_device.is_empty() {
                if lower_ascii(&device) != lower_ascii(&resolved_device) {
                    i -= 1;
                    continue;
                }
            } else {
                resolved_device = device;
            }
        }
        if resolved_absolute {
            if !resolved_device.is_empty() {
                break;
            }
        } else {
            let mut t = path[root_end.min(len)..].to_vec();
            t.push(BACKSLASH);
            t.extend(&resolved_tail);
            resolved_tail = t;
            resolved_absolute = is_absolute;
            if is_absolute && !resolved_device.is_empty() {
                break;
            }
        }
        i -= 1;
    }
    let tail = normalize_string(&resolved_tail, !resolved_absolute, BACKSLASH, is_sep);
    let mut out = resolved_device;
    if resolved_absolute {
        out.push(BACKSLASH);
        out.extend(tail);
        JsStr::from_units(out)
    } else {
        out.extend(tail);
        if out.is_empty() { ".".into() } else { JsStr::from_units(out) }
    }
}
