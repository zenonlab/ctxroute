//! The ported DOMAIN of Node's `test/cadence-differential.test.js`: its value lists (every one
//! carrying an invalid value on purpose), context shapes, memories and filters, and the
//! mixed-radix product it enumerates them with.

use ctxroute_jsvalue::{JsObject, JsValue};

pub const U: JsValue = JsValue::Undefined;
pub const MODES: [&str; 3] = ["dumb", "once", "smart"];
pub const UNITS: [&str; 2] = ["tool", "turn"];

pub fn vals(list: &[&str]) -> Vec<JsValue> {
    list.iter().map(|t| v(t)).collect()
}

pub fn s(t: &str) -> JsValue {
    JsValue::from(t)
}

/// An object keeping every key, an `undefined` value included (as a JS literal does).
pub fn o(fields: Vec<(&str, JsValue)>) -> JsValue {
    let mut out = JsObject::new();
    fields.into_iter().for_each(|(k, x)| out.insert(k.into(), x));
    JsValue::Object(out)
}

pub fn arr(items: Vec<JsValue>) -> JsValue {
    JsValue::Array(items)
}

pub fn nums(list: &[f64]) -> Vec<JsValue> {
    list.iter().map(|n| JsValue::Number(*n)).collect()
}

pub fn words(list: &[&str]) -> Vec<JsValue> {
    list.iter().map(|w| s(w)).collect()
}

/// Row `i` of a cartesian product, decoded mixed-radix (first axis fastest), as Node's `product`.
pub fn product(axes: &[Vec<JsValue>]) -> Vec<Vec<JsValue>> {
    let n = axes.iter().map(Vec::len).product::<usize>();
    (0..n)
        .map(|i| {
            let mut rest = i;
            axes.iter()
                .map(|axis| {
                    let x = axis[rest % axis.len()].clone();
                    rest /= axis.len();
                    x
                })
                .collect()
        })
        .collect()
}

/// The owner sources of the real registry, plus `undefined` (no `owners` at all).
pub fn sources() -> Vec<JsValue> {
    vec![s("file"), s("mcp"), s("skill"), s("tool"), U]
}

/// Node's `VALUES`: every list carries an invalid value, the total fallback is load-bearing.
pub fn values(setting: &str) -> Vec<JsValue> {
    match setting {
        "mode" => vals(&["~", "\"dumb\"", "\"once\"", "\"smart\"", "\"bogus\""]),
        "threshold" => vals(&["~", "0", "1", "3", "\"x\""]),
        "driftUnit" => vals(&["~", "\"tool\"", "\"turn\"", "\"x\""]),
        "enforce" => vals(&["~", "true", "false", "\"x\"", "\"lock\""]),
        "category" => vals(&[
            "~", "\"x\"", "[\"x\"]", "[\"x\",\"y\"]", "\"\"", "[]", "\"bogus\"", "[\"\",\"x\"]",
            "[\"-x\"]", "[\"x\",\"-y\"]", "[[\"x\"],[\"y\"]]", "[[\"x\",\"y\"],[\"-z\"]]",
            "[\"role:main\"]", "[\"role:subagent\",\"-type:Explore\"]", "[\"-role:subagent\"]", "[\"type:deploy\"]", "[[\"x\"],[\"role:subagent\"]]",
            "[\"depth:1\"]", "[\"role:boss\"]", "[\"x\",[\"y\"]]", "[[\"x\"],[]]", "[\"-\"]", "[\"--x\"]",
        ]),
        "cost" => vals(&[
            "~", r#"{"gesture":10}"#, r#"{"session":20}"#, r#"{"gesture":10,"session":20}"#, "{}", r#"{"gesture":0}"#, r#"{"gesture":1.5}"#, r#"{"other":1}"#,
            r#""x""#, "null", r#"{"share":"30%"}"#, r#"{"share":"12.5%"}"#, r#"{"gesture":10,"share":"50%"}"#, r#"{"share":"0%"}"#,
            r#"{"share":"101%"}"#, r#"{"share":30}"#, r#"{"share":"30"}"#, r#"{"share":"-5%"}"#,
        ]),
        "gap" => vals(&[
            "~", r#"{"chars":10}"#, r#"{"share":"20%"}"#, r#"{"chars":10,"share":"20%"}"#, "{}", r#"{"chars":0}"#, r#"{"chars":2.5}"#, r#"{"other":1}"#,
            "5", "null", r#"{"share":"0%"}"#, r#"{"share":"101%"}"#, r#"{"share":20}"#,
        ]),
        "tiers" => vals(&[
            "~", r#"[{"share":"50%","mode":"once"}]"#, r#"[{"share":"20%","threshold":2},{"share":"70%","enforce":true}]"#, "[]", r#"{"share":"50%"}"#,
            r#"[{"mode":"once"}]"#, r#"[{"share":"50%"},{"share":"50%","mode":"dumb"}]"#, r#"[{"share":"50%","inject":"never"}]"#,
            r#"[{"share":"50%","threshold":0}]"#, r#""x""#,
        ]),
        "response" => vals(&[
            "~", "{\"scope\":[\"posted\"]}", "{\"exclude\":[\"error\"]}", "{\"scope\":[[\"a\",\"b\"],[\"c\"]]}",
            "{\"scope\":[\"x\"],\"exclude\":[\"y\"]}", "{}", "{\"scope\":[]}", "{\"foo\":[\"x\"]}", "{\"scope\":[\"a\",[\"b\"]]}",
            "{\"exclude\":[[\"a\"]]}", "\"posted\"", "null",
        ]),
        other => panic!("no domain for {other}"),
    }
}

/// Node's `SESSIONS`: bare lists and strings (the older contract, carrying nothing) and the
/// context shape `{categories, measured}` the engine now receives.
pub fn sessions() -> Vec<JsValue> {
    let ctx = |c: &str, m: &str| o(vec![("categories", v(c)), ("measured", v(m))]);
    let rm = "[\"role\",\"type\"]";
    let mut list = vals(&["~", "[]", "[\"x\"]", "[\"y\"]", "[\"x\",\"y\"]", "[\"z\"]", "\"x\"", "[\"\",\"y\"]"]);
    list.extend([
        ctx("[\"role:main\"]", rm),
        ctx("[\"x\",\"role:main\"]", rm),
        ctx("[\"role:subagent\",\"type:Explore\"]", rm),
        ctx("[\"role:subagent\",\"type:deploy\"]", rm),
        ctx("[\"x\",\"role:subagent\",\"type:deploy\"]", rm),
        ctx("[\"role:subagent\"]", "[\"role\"]"),
        ctx("[\"x\"]", "[]"),
        ctx("[]", "[]"),
        v("{}"),
    ]);
    list
}

/// `source ? { defaults: { [source]: { [key]: value } } } : {}`, after the given leading fields.
pub fn config_with(mut lead: Vec<(&str, JsValue)>, source: &JsValue, key: &str, value: &JsValue) -> JsValue {
    if let JsValue::String(src) = source {
        lead.push(("defaults", o(vec![(&src.to_utf8_lossy(), o(vec![(key, value.clone())]))])));
    }
    o(lead)
}

/// A per-doc memory entry as `decide` writes it.
pub fn entry(since: f64, turn: f64, denied: Option<bool>) -> JsValue {
    let mut f = vec![("seen", JsValue::Bool(true)), ("sinceLastCall", JsValue::Number(since)), ("turn", JsValue::Number(turn))];
    if let Some(d) = denied {
        f.push(("denied", JsValue::Bool(d)));
    }
    o(f)
}

/// Node's `MEMORIES`: `b` lives in memory without being selected, and the two ANTIPHASE pairs.
pub fn memories() -> Vec<JsValue> {
    let e = |since, denied| entry(since, 0.0, denied);
    vec![
        v("{}"),
        o(vec![("a", e(0.0, None))]),
        o(vec![("a", e(2.0, None))]),
        o(vec![("a", e(0.0, Some(true)))]),
        o(vec![("a", e(0.0, Some(false)))]),
        o(vec![("b", e(1.0, None))]),
        o(vec![("a", e(1.0, None)), ("b", e(3.0, None))]),
        o(vec![("a", e(0.0, Some(true))), ("b", e(0.0, Some(false)))]),
        o(vec![("a", e(0.0, Some(false))), ("b", e(0.0, Some(true)))]),
    ]
}

/// Node's `FILTERS`, placed at the global or the category stage by the caller.
pub fn filters() -> Vec<JsValue> {
    vals(&[
        "{}",
        "{\"filterMode\":\"blacklist\",\"filterList\":[\"Bash\"]}",
        "{\"filterMode\":\"whitelist\",\"filterList\":[\"Autre\"]}",
        "{\"filterMode\":\"blacklist\",\"filterList\":[\"*\"]}",
        "{\"filterMode\":\"blacklist\",\"filterList\":[\"stripe\"]}",
        "{\"filterMode\":\"bogus\",\"filterList\":[\"Bash\"]}",
    ])
}

pub use ctxroute_oracle::testkit::case as v;
