//! `docLabel`: the short name a badge shows for an injected text: the file of its first
//! `[source: ...]` tag without `.md`, else its first Markdown title (40 units at most), else empty.

use ctxroute_jsops::to_js_string;
use ctxroute_jstext::is_js_whitespace;
use ctxroute_jsvalue::{JsStr, JsValue};

fn is_terminator(u: u16) -> bool {
    matches!(u, 10 | 13 | 0x2028 | 0x2029)
}

/// `/\[source:\s*([^\]]+)\]/`: the first tag's content (greedy, the blanks given back when the
/// content would otherwise be empty).
fn source_tag(u: &[u16]) -> Option<JsStr> {
    let head: Vec<u16> = "[source:".encode_utf16().collect();
    (0..u.len()).find_map(|i| {
        if !u[i..].starts_with(&head) {
            return None;
        }
        let after = i + head.len();
        let blanks = u[after..].iter().take_while(|&&c| is_js_whitespace(c)).count();
        let body = |from: usize| u[from..].iter().take_while(|&&c| c != 93).count();
        let start = after + blanks;
        let len = body(start);
        if len > 0 && u.get(start + len) == Some(&93) {
            return Some(JsStr::from_units(u[start..start + len].to_vec()));
        }
        // Back off the blanks: `[^\]]` accepts a blank too.
        (after..start).rev().find_map(|s| {
            let len = body(s);
            (len > 0 && u.get(s + len) == Some(&93)).then(|| JsStr::from_units(u[s..s + len].to_vec()))
        })
    })
}

/// `/^#{1,6}[ \t]+(.+)$/m`: the first heading line's text.
fn title(u: &[u16]) -> Option<JsStr> {
    let starts = std::iter::once(0).chain((0..u.len()).filter(|&i| is_terminator(u[i])).map(|i| i + 1));
    starts.into_iter().find_map(|s| {
        let end = s + u[s..].iter().take_while(|&&c| !is_terminator(c)).count();
        let line = &u[s..end];
        let hashes = line.iter().take_while(|&&c| c == 35).count();
        (1..=hashes.min(6)).rev().find_map(|h| {
            let blanks = line[h..].iter().take_while(|&&c| c == 32 || c == 9).count();
            match (blanks, line.len() - h - blanks) {
                (0, _) => None,
                (_, rest) if rest > 0 => Some(JsStr::from_units(line[h + blanks..].to_vec())),
                (b, _) if b >= 2 => Some(JsStr::from_units(line[h + b - 1..].to_vec())),
                _ => None,
            }
        })
    })
}

/// The badge label of an injected text.
pub fn doc_label(doc: &JsValue) -> JsStr {
    let text = to_js_string(doc);
    let u = text.units();
    if let Some(tag) = source_tag(u) {
        let last = tag.units().iter().rposition(|&c| c == 47 || c == 92).map_or(tag.clone(), |i| tag.slice(i as i64 + 1, None));
        let md = JsStr::from(".md");
        return if last.ends_with(&md) { last.slice(0, Some(last.len() as i64 - 3)) } else { last };
    }
    title(u).map_or_else(JsStr::new, |t| t.slice(0, Some(40)))
}
