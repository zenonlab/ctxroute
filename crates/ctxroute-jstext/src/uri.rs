//! `encodeURIComponent` (ECMA-262 Encode with the component's unreserved set): every code point
//! outside `A-Z a-z 0-9 - _ . ! ~ * ' ( )` becomes its UTF-8 bytes as `%XX`, upper-case hex.
//! WARNING: a lone surrogate is a URIError in JavaScript, never a replacement character: it is
//! returned as `Err` so the caller fails where Node throws.

use crate::JsStr;

fn unreserved(c: char) -> bool {
    c.is_ascii_alphanumeric() || "-_.!~*'()".contains(c)
}

/// `encodeURIComponent(s)`; `Err(unit)` names the lone surrogate Node throws on.
pub fn encode_uri_component(s: &JsStr) -> Result<JsStr, u16> {
    let mut out = String::new();
    for cp in s.code_points() {
        let c = cp?;
        if unreserved(c) {
            out.push(c);
            continue;
        }
        let mut buf = [0u8; 4];
        for b in c.encode_utf8(&mut buf).bytes() {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    Ok(JsStr::from(out.as_str()))
}
