//! The posix rule of Node's path module.

use ctxroute_jsvalue::JsStr;

use super::*;

pub fn posix_normalize(path: &JsStr) -> JsStr {
    let p = path.units();
    if p.is_empty() {
        return ".".into();
    }
    let is_absolute = p[0] == SLASH;
    let trailing = p[p.len() - 1] == SLASH;
    let mut n = normalize_string(p, !is_absolute, SLASH, is_posix_sep);
    if n.is_empty() {
        return if is_absolute { "/".into() } else if trailing { "./".into() } else { ".".into() };
    }
    if trailing {
        n.push(SLASH);
    }
    if is_absolute {
        n.insert(0, SLASH);
    }
    JsStr::from_units(n)
}

pub fn posix_join(args: &[&JsStr]) -> JsStr {
    let parts: Vec<&[u16]> = args.iter().map(|a| a.units()).filter(|a| !a.is_empty()).collect();
    if parts.is_empty() {
        return ".".into();
    }
    posix_normalize(&JsStr::from_units(parts.join(&SLASH)))
}

/// `path.posix.resolve(...args)` with the (posix-form) working directory injected.
pub fn posix_resolve(args: &[&JsStr], cwd: &JsStr) -> JsStr {
    let only_dot = args.len() == 1 && (args[0].is_empty() || *args[0] == JsStr::from("."));
    if (args.is_empty() || only_dot) && cwd.units().first() == Some(&SLASH) {
        return cwd.clone();
    }
    let mut resolved: Vec<u16> = Vec::new();
    let mut absolute = false;
    for a in args.iter().rev() {
        if absolute {
            break;
        }
        let p = a.units();
        if p.is_empty() {
            continue;
        }
        let mut next = p.to_vec();
        next.push(SLASH);
        next.extend(&resolved);
        resolved = next;
        absolute = p[0] == SLASH;
    }
    if !absolute {
        let mut next = cwd.units().to_vec();
        next.push(SLASH);
        next.extend(&resolved);
        resolved = next;
        absolute = cwd.units().first() == Some(&SLASH);
    }
    let n = normalize_string(&resolved, !absolute, SLASH, is_posix_sep);
    if absolute {
        let mut out = vec![SLASH];
        out.extend(n);
        JsStr::from_units(out)
    } else if n.is_empty() {
        ".".into()
    } else {
        JsStr::from_units(n)
    }
}
