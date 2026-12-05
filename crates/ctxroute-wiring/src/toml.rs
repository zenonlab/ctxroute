//! The TOML writer of `src/wiring-dialect.js` (spec v1.0.0, the subset this framework
//! generates): bare keys only, booleans, finite numbers, plain strings, tables and arrays of
//! tables. Anything else is REFUSED, never escaped or inlined by guess: a value this writer does
//! not produce is a sign the input is no longer what we think it is.

use ctxroute_jsvalue::{JsObject, JsValue, number_to_string};

use crate::js::dialect_fail;
use ctxroute_jsvalue::quote;

fn bare(k: &str) -> Result<&str, String> {
    if !k.is_empty() && k.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-') {
        return Ok(k);
    }
    dialect_fail(format!("`{k}` cannot be written as a TOML bare key (spec v1.0.0: A-Za-z0-9_- only) \u{2014} quoting it here would be guessing at an escaping this writer deliberately does not implement"))
}

fn refused_unit(u: u16) -> bool {
    u == u16::from(b'"') || u == u16::from(b'\\') || u <= 0x08 || (0x0A..=0x1F).contains(&u) || u == 0x7F
}

fn value(v: &JsValue, at: &str) -> Result<String, String> {
    match v {
        JsValue::Bool(b) => Ok(if *b { "true" } else { "false" }.into()),
        JsValue::Number(x) if x.is_finite() => Ok(number_to_string(*x)),
        JsValue::Number(_) => dialect_fail(format!("`{at}` holds a non-finite number \u{2014} TOML has no writing for it")),
        JsValue::String(t) if t.units().iter().any(|u| refused_unit(*u)) => dialect_fail(format!(
            "`{at}` holds a string this writer refuses to escape ({}) \u{2014} quotation marks, backslashes and control characters need escaping, and this framework generates none of them: a value carrying one is a sign the input is no longer what we think it is, not an invitation to guess",
            quote(v)
        )),
        JsValue::String(t) => Ok(format!("\"{}\"", t.to_utf8_lossy())),
        other => {
            let kind = if matches!(other, JsValue::Null) { "null" } else { other.type_of() };
            dialect_fail(format!("`{at}` holds a value of type {kind}, which this writer does not produce and will not invent"))
        }
    }
}

fn joined(path: &[String]) -> String {
    path.join(".")
}

fn header(path: &[String]) -> Result<String, String> {
    Ok(path.iter().map(|p| bare(p).map(str::to_string)).collect::<Result<Vec<_>, _>>()?.join("."))
}

fn needs_header(o: &JsObject) -> bool {
    o.is_empty() || o.iter().any(|(_, v)| !matches!(v, JsValue::Array(_) | JsValue::Object(_)))
}

fn emit(o: &JsObject, path: &[String], out: &mut Vec<String>) -> Result<(), String> {
    let entries: Vec<(String, &JsValue)> = o.iter().map(|(k, v)| (k.to_utf8_lossy(), v)).collect();
    let scalars: Vec<&(String, &JsValue)> = entries.iter().filter(|(_, v)| !matches!(v, JsValue::Array(_) | JsValue::Object(_))).collect();
    for (k, v) in &scalars {
        let mut at = path.to_vec();
        at.push(k.clone());
        out.push(format!("{} = {}", bare(k)?, value(v, &joined(&at))?));
    }
    if !scalars.is_empty() {
        out.push(String::new());
    }
    for (k, v) in &entries {
        if let JsValue::Object(table) = v {
            let mut p = path.to_vec();
            p.push(k.clone());
            if needs_header(table) {
                out.push(format!("[{}]", header(&p)?));
            }
            emit(table, &p, out)?;
        }
    }
    for (k, v) in &entries {
        if let JsValue::Array(list) = v {
            let mut p = path.to_vec();
            p.push(k.clone());
            for element in list {
                let JsValue::Object(table) = element else {
                    return dialect_fail(format!(
                        "`{}` holds a list of values this writer does not produce \u{2014} only lists of tables are written, and inventing an inline array here would be guessing",
                        joined(&p)
                    ));
                };
                out.push(format!("[[{}]]", header(&p)?));
                emit(table, &p, out)?;
            }
        }
    }
    Ok(())
}

pub fn toml(document: &JsValue) -> Result<String, String> {
    let mut out = Vec::new();
    let empty = JsObject::new();
    let root = match document {
        JsValue::Object(o) => o,
        _ => &empty,
    };
    emit(root, &[], &mut out)?;
    Ok(format!("{}\n", out.join("\n").trim_end_matches('\n')))
}
