//! The doctor reads a wiring as TEXT, exactly as Node's regular expressions do (ports of
//! `declarations`, `coord`, `filePath`, `hookEventsOf` in `src/doctor-wiring-pure.js`): every
//! `"command"`/`"url"` string of the serialized settings, a frame coordinate inside it, the
//! absolute path that ends at a hook file, and the events a raw Codex wiring files a hook under.
//! Each scan reproduces the leftmost-first match of its regular expression, unit for unit.

use ctxroute_jstext::is_js_whitespace;
use ctxroute_jsvalue::{Indent, JsStr, JsValue, stringify};

fn unit(c: char) -> u16 {
    c as u16
}

fn is_digit(u: u16) -> bool {
    (unit('0')..=unit('9')).contains(&u)
}

/// `/"(?:command|url)"\s*:\s*"([^"]+)"/g` over `JSON.stringify(settings)`: the whole matches.
pub fn declarations(settings: &JsValue) -> Vec<JsStr> {
    let text = JsStr::from(stringify(settings, Indent::None).unwrap_or_default());
    let t = text.units();
    let mut out = Vec::new();
    let mut i = 0;
    while i < t.len() {
        match declaration_at(t, i) {
            Some(end) => {
                out.push(JsStr::from_units(t[i..end].to_vec()));
                i = end;
            }
            None => i += 1,
        }
    }
    out
}

fn declaration_at(t: &[u16], i: usize) -> Option<usize> {
    let name = ["\"command\"", "\"url\""].iter().map(|n| n.encode_utf16().collect::<Vec<u16>>()).find(|n| t[i..].starts_with(n))?;
    let mut k = i + name.len();
    k += t[k..].iter().take_while(|u| is_js_whitespace(**u)).count();
    if t.get(k) != Some(&unit(':')) {
        return None;
    }
    k += 1;
    k += t[k..].iter().take_while(|u| is_js_whitespace(**u)).count();
    if t.get(k) != Some(&unit('"')) {
        return None;
    }
    let body = t[k + 1..].iter().take_while(|u| **u != unit('"')).count();
    let close = k + 1 + body;
    (body > 0 && close < t.len()).then_some(close + 1)
}

fn digits(t: &[u16], at: usize) -> Option<f64> {
    let len = t.get(at..)?.iter().take_while(|u| is_digit(**u)).count();
    (len > 0).then(|| String::from_utf16_lossy(&t[at..at + len]).parse().unwrap_or(f64::NAN))
}

/// `--word\s+(\d+)` first, then `[?&]word=(\d+)`.
pub fn coord(text: &JsStr, word: &str) -> Option<f64> {
    let t = text.units();
    let flag: Vec<u16> = format!("--{word}").encode_utf16().collect();
    for i in 0..t.len() {
        if t[i..].starts_with(&flag) {
            let at = i + flag.len();
            let spaces = t[at..].iter().take_while(|u| is_js_whitespace(**u)).count();
            if spaces > 0 {
                if let Some(v) = digits(t, at + spaces) {
                    return Some(v);
                }
            }
        }
    }
    let key: Vec<u16> = format!("{word}=").encode_utf16().collect();
    (1..t.len()).find_map(|i| ((t[i - 1] == unit('?') || t[i - 1] == unit('&')) && t[i..].starts_with(&key)).then(|| digits(t, i + key.len())).flatten())
}

/// The first `X:\...base` or `/...base` (never crossing a quote) in `text`, ending at `base`.
pub fn file_path(text: &JsStr, base: &str) -> Option<JsStr> {
    let t = text.units();
    let b: Vec<u16> = base.encode_utf16().collect();
    let base_from = |from: usize| -> Option<usize> {
        let mut k = from;
        while k <= t.len() {
            if t[k..].starts_with(&b) {
                return Some(k);
            }
            if t.get(k) == Some(&unit('"')) || k == t.len() {
                return None;
            }
            k += 1;
        }
        None
    };
    for i in 0..t.len() {
        let drive = t.len() > i + 2 && (t[i] < 128 && (t[i] as u8).is_ascii_alphabetic()) && t[i + 1] == unit(':') && (t[i + 2] == unit('\\') || t[i + 2] == unit('/'));
        let found = if drive { base_from(i + 3) } else { None }.or_else(|| if t[i] == unit('/') { base_from(i + 1) } else { None });
        if let Some(k) = found {
            let mut out = t[i..k].to_vec();
            out.extend_from_slice(&b);
            return Some(JsStr::from_units(out));
        }
    }
    None
}

fn is_upper(u: u16) -> bool {
    (unit('A')..=unit('Z')).contains(&u)
}

fn is_letter(u: u16) -> bool {
    is_upper(u) || (unit('a')..=unit('z')).contains(&u)
}

/// One mark of `/hooks\.([A-Z][A-Za-z]+)|"([A-Z][A-Za-z]+)"\s*:/g`: (end, event name).
fn mark_at(t: &[u16], i: usize) -> Option<(usize, Vec<u16>)> {
    let name_at = |k: usize| -> Option<usize> {
        let len = t.get(k..)?.iter().take_while(|u| is_letter(**u)).count();
        (len >= 2 && is_upper(t[k])).then_some(k + len)
    };
    let prefix: Vec<u16> = "hooks.".encode_utf16().collect();
    if t[i..].starts_with(&prefix) {
        if let Some(end) = name_at(i + prefix.len()) {
            return Some((end, t[i + prefix.len()..end].to_vec()));
        }
    }
    if t[i] == unit('"') {
        let end = name_at(i + 1)?;
        if t.get(end) != Some(&unit('"')) {
            return None;
        }
        let mut k = end + 1;
        k += t[k..].iter().take_while(|u| is_js_whitespace(**u)).count();
        if t.get(k) == Some(&unit(':')) {
            return Some((k + 1, t[i + 1..end].to_vec()));
        }
    }
    None
}

/// The events a raw wiring files `file` under: each mark owns the text up to the next mark.
pub fn hook_events_of(raw: &JsStr, file: &JsStr) -> Vec<JsStr> {
    let t = raw.units();
    let mut marks: Vec<(usize, Vec<u16>)> = Vec::new();
    let mut i = 0;
    while i < t.len() {
        match mark_at(t, i) {
            Some((end, name)) => {
                marks.push((i, name));
                i = end;
            }
            None => i += 1,
        }
    }
    let mut events: Vec<Vec<u16>> = Vec::new();
    for (n, (start, name)) in marks.iter().enumerate() {
        let end = marks.get(n + 1).map_or(t.len(), |m| m.0);
        if JsStr::from_units(t[*start..end].to_vec()).includes(file) && !events.contains(name) {
            events.push(name.clone());
        }
    }
    events.sort();
    events.into_iter().map(JsStr::from_units).collect()
}
