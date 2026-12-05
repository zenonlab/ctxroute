//! `Number(v)`: ToNumber over JSON-shaped values, with the StringToNumber grammar (JS
//! whitespace trimmed, empty is 0, `0x` / `0o` / `0b` integers, `Infinity`, decimal literals).
//! WARNING: never hand a string to Rust's `parse::<f64>` unchecked: it accepts "inf", "nan" and
//! "infinity", which are NaN in JS. The grammar is validated first, byte by byte.

use ctxroute_jsvalue::{JsStr, JsValue};

/// `v + 1` as JavaScript adds: a text (or an object, through its text) is extended, anything else
/// is counted. The ONE owner of this rule: the gate and the cadence model both call it.
pub fn plus_one(v: &JsValue) -> JsValue {
    match v {
        JsValue::String(_) | JsValue::Object(_) | JsValue::Array(_) => {
            let mut s = crate::to_js_string(v);
            s.push_str(&JsStr::from("1"));
            JsValue::String(s)
        }
        other => JsValue::Number(to_number(other) + 1.0),
    }
}

/// `Number(v)`.
pub fn to_number(v: &JsValue) -> f64 {
    match v {
        JsValue::Undefined => f64::NAN,
        JsValue::Null => 0.0,
        JsValue::Bool(b) => f64::from(u8::from(*b)),
        JsValue::Number(n) => *n,
        JsValue::String(s) => string_to_number(s),
        JsValue::Array(_) => string_to_number(&crate::to_js_string(v)),
        JsValue::Object(_) => f64::NAN,
    }
}

fn string_to_number(s: &JsStr) -> f64 {
    let t = s.trim();
    let Some(text) = t.units().iter().map(|&u| u8::try_from(u).ok().filter(u8::is_ascii)).collect::<Option<Vec<u8>>>() else {
        return f64::NAN;
    };
    if text.is_empty() {
        return 0.0;
    }
    if text.len() > 2 && text[0] == b'0' {
        let radix = match text[1] {
            b'x' | b'X' => 16,
            b'o' | b'O' => 8,
            b'b' | b'B' => 2,
            _ => 0,
        };
        if radix != 0 {
            return radix_integer(&text[2..], radix);
        }
    }
    let (sign, body) = match text[0] {
        b'-' => (-1.0, &text[1..]),
        b'+' => (1.0, &text[1..]),
        _ => (1.0, &text[..]),
    };
    if body == b"Infinity" {
        return sign * f64::INFINITY;
    }
    if !decimal_literal(body) {
        return f64::NAN;
    }
    std::str::from_utf8(body).ok().and_then(|b| b.parse::<f64>().ok()).map_or(f64::NAN, |n| sign * n)
}

/// StrUnsignedDecimalLiteral: digits [. digits] or . digits, then an optional exponent.
fn decimal_literal(b: &[u8]) -> bool {
    let digits = |from: usize| b[from..].iter().take_while(|c| c.is_ascii_digit()).count();
    let int = digits(0);
    let mut i = int;
    let mut frac = 0;
    if b.get(i) == Some(&b'.') {
        frac = digits(i + 1);
        i += 1 + frac;
    }
    if int + frac == 0 {
        return false;
    }
    if matches!(b.get(i), Some(b'e' | b'E')) {
        i += 1;
        if matches!(b.get(i), Some(b'+' | b'-')) {
            i += 1;
        }
        let exp = digits(i);
        if exp == 0 {
            return false;
        }
        i += exp;
    }
    i == b.len()
}

/// An integer in a power-of-two radix, correctly rounded (half to even) to a double.
fn radix_integer(digits: &[u8], radix: u32) -> f64 {
    let mut bits: Vec<bool> = Vec::new();
    let width = radix.trailing_zeros() as usize;
    for &d in digits {
        let Some(v) = char::from(d).to_digit(radix) else { return f64::NAN };
        bits.extend((0..width).rev().map(|k| (v >> k) & 1 == 1));
    }
    let first = bits.iter().position(|&b| b).unwrap_or(bits.len());
    let bits = &bits[first..];
    if bits.len() <= 53 {
        return bits.iter().fold(0.0, |acc, &b| acc * 2.0 + f64::from(u8::from(b)));
    }
    let mut mantissa = bits[..53].iter().fold(0u64, |acc, &b| (acc << 1) | u64::from(b));
    let half = bits[53];
    let sticky = bits[54..].iter().any(|&b| b);
    if half && (sticky || mantissa & 1 == 1) {
        mantissa += 1;
    }
    let exponent = i32::try_from(bits.len() - 53).unwrap_or(i32::MAX);
    (mantissa as f64) * 2f64.powi(exponent)
}
