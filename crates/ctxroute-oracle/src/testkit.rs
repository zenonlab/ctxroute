//! The differential harness every port's test shares, owned here ONCE: a case written as JSON
//! text (`~` = `undefined`), and a `Judge` that compares one Rust answer with Node's (a refusal
//! by its exact message) and keeps the distinct answers Node gave per function, so a test can
//! demand an anti-vacuity FLOOR: a grid that collapses to one case goes red.

use std::collections::HashSet;

use ctxroute_jsvalue::{JsStr, JsValue, parse, quote};

use crate::{Oracle, same};

/// A domain value written as JSON text; `~` is `undefined`, which JSON cannot write.
pub fn case(text: &str) -> JsValue {
    if text == "~" { JsValue::Undefined } else { parse(&JsStr::from(text)).unwrap_or_else(|_| panic!("domain JSON {text}")) }
}

pub struct Judge {
    pub oracle: Oracle,
    seen: HashSet<String>,
}

fn rendered(r: &Result<JsValue, String>) -> String {
    match r {
        Ok(x) => quote(x),
        Err(e) => format!("ERR {e}"),
    }
}

/// 600 characters of `text`, starting 200 before `from` (the first divergence), so a
/// difference deep in a large answer is SHOWN rather than cut off before it.
fn window(text: &str, from: usize) -> String {
    let start = from.saturating_sub(200);
    let head = if start > 0 { format!("...@{from}: ") } else { String::new() };
    head + &text.chars().skip(start).take(600).collect::<String>()
}

impl Judge {
    pub fn spawn() -> Judge {
        Judge { oracle: Oracle::spawn().expect("oracle"), seen: HashSet::new() }
    }

    /// Node's `call(...args)` must equal `mine`; `label` names the function for its floor.
    pub fn check(&mut self, call: &str, label: &str, args: Vec<JsValue>, mine: Result<JsValue, String>) {
        let node = self.oracle.call(call, &args);
        let equal = match (&mine, &node) {
            (Ok(a), Ok(b)) => same(a, b),
            (Err(a), Err(b)) => a == b,
            _ => false,
        };
        let input: Vec<String> = args.iter().map(quote).collect();
        let (r, n) = (rendered(&mine), rendered(&node));
        let at = r.chars().zip(n.chars()).take_while(|(x, y)| x == y).count();
        assert!(equal, "{label}({}): rust={} node={}", input.join(", "), window(&r, at), window(&n, at));
        // The WHOLE answer is the key: a cut display would merge answers that differ after it.
        let whole = match &node {
            Ok(x) => quote(x),
            Err(e) => format!("ERR {e}"),
        };
        self.seen.insert(format!("{label}\u{0}{whole}"));
    }

    /// At least `min` distinct answers were seen for `label`.
    pub fn floor(&self, label: &str, min: usize) {
        let prefix = format!("{label}\u{0}");
        let count = self.seen.iter().filter(|k| k.starts_with(&prefix)).count();
        assert!(count >= min, "suspicious {label} domain: {count} distinct answers, floor {min}");
    }
}
