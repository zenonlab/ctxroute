//! G16: the JS shapes every port writes and the differential harness every test shares have ONE
//! owner each. Found 2026-11-26: ~25 files held their own `obj`/`json`/`field`/`Judge`, and the
//! Judge copies had already drifted (a floor key cut at 600 characters merged distinct answers).
//! A copy is recognised by what it DOES (its body), never by its name: a renamed copy is still
//! a copy. A line that matches outside its owner is red unless a TYPED exception, from the
//! closed list below, names that file, that shape and its reason; an exception that no longer
//! matches anything is red too (a dead exception hides the next copy).

use crate::lexer::scan;
use crate::report::Report;
use crate::workspace::CrateSrc;

/// One owned shape: its owner file and the fingerprint of a copy. `code` needles are searched in
/// the code with literals blanked, `raw` needles in the raw line; all must be on one line.
pub struct Shape {
    pub name: &'static str,
    pub owner: &'static str,
    pub code: &'static [&'static str],
    pub raw: &'static [&'static str],
}

pub const SHAPES: [Shape; 10] = [
    Shape { name: "object", owner: "crates/ctxroute-jsvalue/src/shape.rs", code: &["o.insert(k.into(), v)"], raw: &[] },
    Shape { name: "quote", owner: "crates/ctxroute-jsvalue/src/shape.rs", code: &["stringify(", "unwrap_or_else("], raw: &["\"undefined\""] },
    Shape { name: "field", owner: "crates/ctxroute-jsvalue/src/shape.rs", code: &[".get(", "unwrap_or(&JsValue::Undefined)"], raw: &[] },
    Shape { name: "field", owner: "crates/ctxroute-jsvalue/src/shape.rs", code: &[".get(", ".cloned().unwrap_or(JsValue::Undefined)"], raw: &[] },
    Shape { name: "items", owner: "crates/ctxroute-jsvalue/src/shape.rs", code: &[".as_array().unwrap_or(&[])"], raw: &[] },
    Shape { name: "texts", owner: "crates/ctxroute-jsvalue/src/shape.rs", code: &[".cloned().map(JsValue::String)"], raw: &[] },
    Shape { name: "number or null", owner: "crates/ctxroute-jsvalue/src/shape.rs", code: &["map_or(JsValue::Null, JsValue::Number)"], raw: &[] },
    Shape { name: "spread", owner: "crates/ctxroute-jsvalue/src/shape.rs", code: &["as_object().cloned().unwrap_or_default()"], raw: &[] },
    Shape { name: "case", owner: "crates/ctxroute-oracle/src/testkit.rs", code: &["parse("], raw: &["\"~\""] },
    Shape { name: "judge", owner: "crates/ctxroute-oracle/src/testkit.rs", code: &["assert!("], raw: &["distinct answers"] },
];

/// Why a matching line is not a copy. A closed list: a free-text exception is refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// The key is a JS value coerced by `String(key)`, not a field name.
    ComputedKey,
    /// An element of a Rust slice or array by index, not an object field.
    ArrayIndex,
    /// `v[key]` over own data (objects, array and string indexes, `length`): a superset of a
    /// field read, owned by ctxroute-jsops.
    Property,
    /// Starts from an existing object (`{ ...base, k: v }`), not an object literal.
    Spread,
}

pub struct Exception {
    pub file: &'static str,
    pub shape: &'static str,
    pub kind: Kind,
    pub reason: &'static str,
}

pub const EXCEPTIONS: [Exception; 6] = [
    Exception { file: "crates/ctxroute-paths/src/declared.rs", shape: "field", kind: Kind::ArrayIndex, reason: "argv[i + 1] read past the end as undefined" },
    Exception { file: "crates/ctxroute-jsops/src/lib.rs", shape: "field", kind: Kind::Property, reason: "prop() is JS property access over objects, arrays and strings" },
    Exception { file: "crates/ctxroute-wiring/src/js.rs", shape: "field", kind: Kind::ComputedKey, reason: "field_at reads obj[String(key)] for a key that is a JS value" },
    Exception { file: "crates/ctxroute-doctor-model/src/deploy.rs", shape: "field", kind: Kind::ArrayIndex, reason: "argv[i + 1] read past the end as undefined" },
    Exception { file: "crates/ctxroute-lib/src/args.rs", shape: "field", kind: Kind::ArrayIndex, reason: "argv[i + 1] read past the end as undefined" },
    Exception { file: "crates/ctxroute-wrapup/src/js.rs", shape: "object", kind: Kind::Spread, reason: "spread_with builds { ...base, k: v } over an existing object" },
];

/// The shapes a line copies: (code line with literals blanked, raw line).
pub fn copies(code: &str, raw: &str) -> Vec<&'static str> {
    SHAPES
        .iter()
        .filter(|s| (!s.code.is_empty() || !s.raw.is_empty()) && s.code.iter().all(|n| code.contains(n)) && s.raw.iter().all(|n| raw.contains(n)))
        .map(|s| s.name)
        .collect()
}

pub fn check(crates: &[CrateSrc]) -> Report {
    check_with(crates, &EXCEPTIONS)
}

pub fn check_with(crates: &[CrateSrc], exceptions: &[Exception]) -> Report {
    let mut r = Report::new("G16 one owner per shape", "file(s)");
    let mut used = vec![false; exceptions.len()];
    for f in crates.iter().flat_map(|c| &c.files) {
        r.examined += 1;
        let code = scan(&f.text).code;
        for (n, (c, raw)) in code.lines().zip(f.text.lines()).enumerate() {
            for shape in copies(c, raw) {
                let owner = SHAPES.iter().find(|s| s.name == shape).map_or("", |s| s.owner);
                if f.rel == owner {
                    continue;
                }
                if let Some(i) = exceptions.iter().position(|e| e.file == f.rel && e.shape == shape) {
                    used[i] = true;
                    continue;
                }
                r.violations.push(format!("{}:{}: a copy of `{shape}`, owned by {owner}: use it, or declare a typed exception", f.rel, n + 1));
            }
        }
    }
    for (e, live) in exceptions.iter().zip(used) {
        if !live {
            r.violations.push(format!("{}: dead {:?} exception for `{}` (nothing matches it any more): remove it", e.file, e.kind, e.shape));
        }
    }
    r
}
