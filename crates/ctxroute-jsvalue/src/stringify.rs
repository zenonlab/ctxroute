//! `JSON.stringify(value, null, indent)`: well-formed output (lone surrogates escaped as
//! `\udxxx`), `undefined` dropped from objects and written `null` in arrays, non-finite numbers
//! written `null`, `-0` written `0`, key order = the JS own-key order of `JsObject`.

use crate::{JsStr, JsValue, number_to_string};

/// The third argument of JSON.stringify.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Indent {
    None,
    /// `JSON.stringify(v, null, n)`: n spaces per level (JS clamps n to 10).
    Spaces(usize),
}

/// `JSON.stringify(value, null, indent)`; None when the result is `undefined`.
pub fn stringify(value: &JsValue, indent: Indent) -> Option<String> {
    let gap = match indent {
        Indent::None => String::new(),
        Indent::Spaces(n) => " ".repeat(n.min(10)),
    };
    let mut out = String::new();
    write(value, &gap, "", &mut out).then_some(out)
}

/// Writes `value`; false when it is `undefined` (nothing written).
fn write(value: &JsValue, gap: &str, indent: &str, out: &mut String) -> bool {
    match value {
        JsValue::Undefined => return false,
        JsValue::Null => out.push_str("null"),
        JsValue::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        JsValue::Number(n) if n.is_finite() => out.push_str(&number_to_string(*n)),
        JsValue::Number(_) => out.push_str("null"),
        JsValue::String(s) => quote(s, out),
        JsValue::Array(items) => {
            if items.is_empty() {
                out.push_str("[]");
                return true;
            }
            let inner = format!("{indent}{gap}");
            out.push('[');
            for (i, item) in items.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                newline(gap, &inner, out);
                if !write(item, gap, &inner, out) {
                    out.push_str("null");
                }
            }
            newline(gap, indent, out);
            out.push(']');
        }
        JsValue::Object(obj) => {
            let inner = format!("{indent}{gap}");
            let mut first = true;
            out.push('{');
            for (key, item) in obj.iter() {
                if matches!(item, JsValue::Undefined) {
                    continue;
                }
                if !first {
                    out.push(',');
                }
                first = false;
                newline(gap, &inner, out);
                quote(key, out);
                out.push_str(if gap.is_empty() { ":" } else { ": " });
                write(item, gap, &inner, out);
            }
            if !first {
                newline(gap, indent, out);
            }
            out.push('}');
        }
    }
    true
}

fn newline(gap: &str, indent: &str, out: &mut String) {
    if !gap.is_empty() {
        out.push('\n');
        out.push_str(indent);
    }
}

/// ECMAScript QuoteJSONString (well-formed JSON.stringify).
fn quote(s: &JsStr, out: &mut String) {
    out.push('"');
    for p in s.code_points() {
        match p {
            Ok('"') => out.push_str("\\\""),
            Ok('\\') => out.push_str("\\\\"),
            Ok('\u{08}') => out.push_str("\\b"),
            Ok('\u{0C}') => out.push_str("\\f"),
            Ok('\n') => out.push_str("\\n"),
            Ok('\r') => out.push_str("\\r"),
            Ok('\t') => out.push_str("\\t"),
            Ok(c) if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            Ok(c) => out.push(c),
            Err(unit) => out.push_str(&format!("\\u{unit:04x}")),
        }
    }
    out.push('"');
}
