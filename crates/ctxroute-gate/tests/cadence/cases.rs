//! The CASES of the cadence differential: what the Rust gate computes for each, and the call
//! Node's gate and its independent model receive for the same arguments. One builder per cell of
//! Node's file, same axes, same values.

use super::domain::*;
use ctxroute_cadence_spec as spec;
use ctxroute_category::facts_of;
use ctxroute_gate as gate;
use ctxroute_jsvalue::{JsStr, JsValue};
use ctxroute_jsvalue::quote;

/// What the Rust side computes for a case.
pub enum Kind {
    Decide,
    Resolve(&'static str),
    Excluded,
}

/// One confrontation: the same arguments to the Rust gate, Node's gate and the model, computed
/// in the worker threads (never on the building thread). `pick` compares only
/// `{inject, categoryOut}` with the model (what Node's own cell compares).
pub struct Case {
    pub section: &'static str,
    pub kind: Kind,
    pub gate_name: &'static str,
    pub spec_name: &'static str,
    pub args: Vec<JsValue>,
    pub spec_args: Option<Vec<JsValue>>,
    pub pick: bool,
}

impl Case {
    pub fn rust(&self) -> JsValue {
        let a = &self.args;
        match self.kind {
            Kind::Decide => rust_decide(a),
            Kind::Resolve(setting) => gate::resolve_setting(setting, &a[0], &a[1], &a[2]),
            Kind::Excluded => JsValue::Bool(gate::category_excluded(&a[0], &a[1], &a[2], &a[3])),
        }
    }

    /// What the RUST model (`ctxroute-cadence-spec`) says for the same arguments.
    pub fn rust_model(&self) -> JsValue {
        let a = &self.args;
        match self.kind {
            Kind::Decide => model_decide(a),
            Kind::Resolve(setting) => match self.spec_name {
                "categoryOf" => arr(spec::category_of(&a[0], &a[1], &a[2]).into_iter().map(|c| arr(c.into_iter().map(JsValue::String).collect())).collect()),
                "answerFilterOf" => spec::answer_filter_of(&a[0], &a[1], &a[2]),
                _ => spec::resolve(setting, &a[0], &a[1], &a[2]),
            },
            Kind::Excluded => JsValue::Bool(spec::category_excluded_spec(&a[0], &a[1], &a[2], &a[3])),
        }
    }

    /// The same comparison view the differential uses between the gate and its model.
    pub fn view(&self, x: &JsValue) -> String {
        if self.pick { pick_of(x) } else { quote(x) }
    }

    /// `[gateName, specName, args, specArgs?]`, the shape of the oracle's `gate.pairs`.
    pub fn wire(&self) -> JsValue {
        arr(vec![s(self.gate_name), s(self.spec_name), arr(self.args.clone()), self.spec_args.clone().map_or(U, arr)])
    }

    pub fn label(&self) -> String {
        format!("{} {}", self.section, quote(&arr(self.args.clone())))
    }
}

/// The model's `decide(...args)`: the gauge exists only when the case carries one (Node's oracle
/// builds it only then), its sizes and session read as JavaScript adds them (absent = NaN).
fn model_decide(args: &[JsValue]) -> JsValue {
    let answered = (!matches!(args[8], JsValue::Undefined)).then_some(&args[8]);
    let selected: Vec<JsStr> = args[2].items().iter().filter_map(|d| d.as_str().cloned()).collect();
    let sizes = args[9].get("sizes").cloned().unwrap_or(U);
    let size = move |doc: &JsStr| sizes.as_object().and_then(|m| m.get(doc)).map_or(f64::NAN, ctxroute_jsops::to_number);
    let gauge = ctxroute_jsops::truthy(&args[9]).then(|| spec::Gauge {
        received: args[9].get("session").map_or(f64::NAN, ctxroute_jsops::to_number),
        window: args[9].get("window").and_then(JsValue::as_f64),
        weight: &size,
    });
    spec::decide(&args[0], &args[1], &selected, &args[3], &args[4], &args[5], &args[6], &args[7], answered, gauge.as_ref())
}

/// `gate.decide(...args)` in Rust: the context facts read as Node's `admits` reads them, the
/// meter rebuilt from `{sizes, session}`.
fn rust_decide(args: &[JsValue]) -> JsValue {
    let facts = facts_of(&args[7]);
    let after = (!matches!(args[8], JsValue::Undefined)).then_some(&args[8]);
    let matched: Vec<JsStr> = args[2].items().iter().filter_map(|d| if let JsValue::String(x) = d { Some(x.clone()) } else { None }).collect();
    let sizes = args[9].get("sizes").cloned().unwrap_or(U);
    let size = move |doc: &JsStr| sizes.as_object().and_then(|m| m.get(doc)).and_then(JsValue::as_f64).unwrap_or(f64::NAN);
    let session = args[9].get("session").and_then(JsValue::as_f64).unwrap_or(0.0);
    let meter = matches!(args[9], JsValue::Object(_)).then(|| gate::Meter { size: &size, session, window: args[9].get("window").and_then(JsValue::as_f64) });
    let g = gate::Gesture { config: &args[0], decls: &args[1], state: &args[3], turn_count: &args[4], owners: &args[5], tool: &args[6], facts: Some(&facts), after };
    gate::decide(&g, &matched, meter.as_ref()).to_value()
}

fn decide_case(section: &'static str, mut args: Vec<JsValue>, pick: bool) -> Case {
    args.resize(10, U);
    Case { section, kind: Kind::Decide, gate_name: "decide", spec_name: "decide", args, spec_args: None, pick }
}

/// `{inject, categoryOut}` of a decision, as text.
pub fn pick_of(x: &JsValue) -> String {
    let field = |k: &str| x.get(k).cloned().unwrap_or(U);
    quote(&o(vec![("inject", field("inject")), ("categoryOut", field("categoryOut"))]))
}

const GLOBAL_KEY: [(&str, &str); 4] = [("mode", "mode"), ("threshold", "defaultThreshold"), ("driftUnit", "defaultDriftUnit"), ("enforce", "enforce")];
const RESOLVERS: [(&str, &str); 9] = [
    ("mode", "modeForDoc"), ("threshold", "thresholdForDoc"), ("driftUnit", "driftUnitForDoc"), ("enforce", "enforceForDoc"),
    ("category", "categoryForDoc"), ("response", "responseForDoc"), ("cost", "costForDoc"), ("gap", "gapForDoc"), ("tiers", "tiersForDoc"),
];

fn resolver(setting: &str) -> &'static str {
    RESOLVERS.iter().find(|(k, _)| *k == setting).map(|(_, f)| *f).expect("a resolver")
}

fn cascade_case(setting: &'static str, config: JsValue, decl: JsValue, source: &JsValue, spec_name: &'static str) -> Case {
    let args = vec![config, decl, source.clone()];
    let spec_args = if spec_name == "resolve" { Some([vec![s(setting)], args.clone()].concat()) } else { None };
    Case { section: setting, kind: Kind::Resolve(setting), gate_name: resolver(setting), spec_name, args, spec_args, pick: false }
}

/// (1) the 4-stage cascade of the scalar settings.
pub fn scalar_cascades() -> Vec<Case> {
    GLOBAL_KEY
        .iter()
        .flat_map(|(setting, global)| {
            product(&[values(setting), values(setting), values(setting), sources()]).into_iter().map(move |r| {
                let config = config_with(vec![(global, r[2].clone())], &r[3], setting, &r[1]);
                cascade_case(setting, config, o(vec![(setting, r[0].clone())]), &r[3], "resolve")
            })
        })
        .collect()
}

/// (1bis) `category`: the cascade, then the exclusion against every context shape.
pub fn category_cases() -> Vec<Case> {
    let mut out = Vec::new();
    for r in product(&[values("category"), values("category"), sources()]) {
        let config = config_with(vec![], &r[2], "category", &r[1]);
        let decl = o(vec![("category", r[0].clone())]);
        out.push(cascade_case("category", config.clone(), decl.clone(), &r[2], "categoryOf"));
        out.extend(sessions().into_iter().map(|session| {
            let args = vec![config.clone(), decl.clone(), r[2].clone(), session];
            Case { section: "EXCLUSION", kind: Kind::Excluded, gate_name: "categoryExcluded", spec_name: "categoryExcludedSpec", args, spec_args: None, pick: false }
        }));
    }
    out
}

/// (1ter) `response`, (7) `cost` (two stages).
pub fn object_cascades() -> Vec<Case> {
    let two = |setting: &'static str, spec: &'static str| {
        product(&[values(setting), values(setting), sources()]).into_iter().map(move |r| {
            cascade_case(setting, config_with(vec![], &r[2], setting, &r[1]), o(vec![(setting, r[0].clone())]), &r[2], spec)
        })
    };
    two("response", "answerFilterOf").chain(two("cost", "resolve")).collect()
}

/// (2)(3) delivery and drift, both units: the memory is built so the drift is exactly `derive`.
pub fn delivery_cases() -> Vec<Case> {
    let bools = vec![JsValue::Bool(false), JsValue::Bool(true)];
    product(&[words(&MODES), words(&UNITS), nums(&[1.0, 2.0, 3.0, 4.0]), bools, nums(&[0.0, 1.0, 2.0, 3.0]), nums(&[0.0, 5.0])])
        .into_iter()
        .map(|r| {
            let (seen, derive, turn) = (r[3] == JsValue::Bool(true), r[4].as_f64().unwrap_or(0.0), r[5].as_f64().unwrap_or(0.0));
            let tool = r[1] == s("tool");
            let state = if seen { o(vec![("a", entry(if tool { derive } else { 0.0 }, turn - if tool { 0.0 } else { derive }, None))]) } else { v("{}") };
            let decls = o(vec![("a", o(vec![("mode", r[0].clone()), ("threshold", r[2].clone()), ("driftUnit", r[1].clone())]))]);
            decide_case("delivery", vec![v("{}"), decls, v("[\"a\"]"), state, r[5].clone(), v("{\"a\":\"file\"}"), s("Bash")], false)
        })
        .collect()
}

/// (4)(5) memory, alternation (antiphase included) and the filter at either stage.
pub fn memory_cases() -> Vec<Case> {
    let matched_x_enforce_b: Vec<JsValue> = ["[\"a\"]", "[\"a\",\"b\"]", "[]"].iter().flat_map(|m| [arr(vec![v(m), JsValue::Bool(false)]), arr(vec![v(m), JsValue::Bool(true)])]).collect();
    let axes = [words(&MODES), vals(&["~", "true", "false"]), words(&UNITS), memories(), filters(), vals(&["false", "true"]), words(&["Bash", "mcp__stripe__pay"]), matched_x_enforce_b];
    product(&axes)
        .into_iter()
        .map(|r| {
            let config = if r[5] == JsValue::Bool(true) { o(vec![("defaults", o(vec![("file", r[4].clone())]))]) } else { r[4].clone() };
            let pair = r[7].as_array().expect("pair");
            let decls = o(vec![
                ("a", o(vec![("mode", r[0].clone()), ("threshold", JsValue::Number(2.0)), ("driftUnit", r[2].clone()), ("enforce", r[1].clone())])),
                ("b", o(vec![("mode", s("smart")), ("threshold", JsValue::Number(2.0)), ("driftUnit", s("tool")), ("enforce", pair[1].clone())])),
            ]);
            let args = vec![config, decls, pair[0].clone(), r[3].clone(), JsValue::Number(3.0), v("{\"a\":\"file\",\"b\":\"file\"}"), r[6].clone()];
            decide_case("memory", args, false)
        })
        .collect()
}

/// (7) a doc watching a volume (`plain` weighs 6, `watcher` 100), under every window form.
pub fn cost_cases() -> Vec<Case> {
    let levels = vals(&[
        r#"{"gesture":5}"#, r#"{"gesture":6}"#, r#"{"session":14}"#, r#"{"session":15}"#, r#"{"gesture":99,"session":14}"#, r#"{"gesture":5,"session":99}"#,
        r#"{"share":"12%"}"#, r#"{"share":"30%"}"#, r#"{"share":"29.9%"}"#, r#"{"gesture":99,"share":"11%"}"#,
    ]);
    let memos = vec![v("{}"), o(vec![("plain", entry(1.0, 0.0, None)), ("watcher", entry(9.0, 0.0, None))])];
    product(&[levels, nums(&[0.0, 9.0]), words(&MODES), words(&MODES), vals(&["~", "true"]), memos, vals(&["~", "null", "0", "50"])])
        .into_iter()
        .map(|r| {
            let decls = o(vec![
                ("plain", o(vec![("mode", r[3].clone()), ("threshold", JsValue::Number(2.0)), ("driftUnit", s("tool"))])),
                ("watcher", o(vec![("mode", r[2].clone()), ("threshold", JsValue::Number(2.0)), ("driftUnit", s("tool")), ("enforce", r[4].clone()), ("cost", r[0].clone())])),
            ]);
            let gauge = o(vec![("sizes", v("{\"plain\":6,\"watcher\":100}")), ("session", r[1].clone()), ("window", r[6].clone())]);
            let args = vec![v("{}"), decls, v("[\"plain\",\"watcher\"]"), r[5].clone(), JsValue::Number(3.0), v("{\"plain\":\"file\",\"watcher\":\"file\"}"), s("Edit"), U, U, gauge];
            decide_case("cost", args, false)
        })
        .collect()
}

/// (8)(9) the 4-stage cascade of `gap` and of `tiers` (global `defaultGap`/`defaultTiers`).
pub fn volume_cascades() -> Vec<Case> {
    [("gap", "defaultGap"), ("tiers", "defaultTiers")]
        .into_iter()
        .flat_map(|(setting, global)| {
            product(&[values(setting), values(setting), values(setting), sources()]).into_iter().map(move |r| {
                let config = config_with(vec![(global, r[2].clone())], &r[3], setting, &r[1]);
                cascade_case(setting, config, o(vec![(setting, r[0].clone())]), &r[3], "resolve")
            })
        })
        .collect()
}

/// The pressure cells' call: `a` carries the rhythm under test, `b` is a smart neighbour.
fn pressure_case(section: &'static str, decls: JsValue, matched: &JsValue, memo: &JsValue, session: &JsValue, window: &JsValue) -> Case {
    let gauge = o(vec![("sizes", v(r#"{"a":6,"b":6}"#)), ("session", session.clone()), ("window", window.clone())]);
    let list = if *matched == JsValue::Bool(true) { v(r#"["a"]"#) } else { v(r#"["b"]"#) };
    let args = vec![v("{}"), decls, list, memo.clone(), JsValue::Number(3.0), v(r#"{"a":"file","b":"file"}"#), s("Edit"), U, U, gauge];
    decide_case(section, args, false)
}

/// (8) a repetition spaced out by `gap`.
pub fn gap_cases() -> Vec<Case> {
    let gaps = vals(&[r#"{"chars":10}"#, r#"{"share":"20%"}"#, r#"{"chars":10,"share":"20%"}"#, r#"{"chars":31}"#]);
    let memos = vals(&[
        "{}",
        r#"{"a":{"seen":true,"sinceLastCall":0,"turn":0}}"#,
        r#"{"a":{"seen":true,"sinceLastCall":5,"turn":0,"at":0}}"#,
        r#"{"a":{"seen":true,"sinceLastCall":5,"turn":0,"at":21},"b":{"seen":true,"sinceLastCall":1,"turn":0}}"#,
        r#"{"a":{"seen":true,"sinceLastCall":1,"turn":0,"at":20,"denied":true}}"#,
    ]);
    product(&[gaps, words(&MODES), vals(&["~", "true"]), memos, nums(&[20.0, 30.0]), vals(&["~", "0", "50"]), vals(&["true", "false"])])
        .into_iter()
        .map(|r| {
            let decls = o(vec![
                ("a", o(vec![("mode", r[1].clone()), ("threshold", JsValue::Number(2.0)), ("driftUnit", s("tool")), ("enforce", r[2].clone()), ("gap", r[0].clone())])),
                ("b", o(vec![("mode", s("smart")), ("threshold", JsValue::Number(2.0))])),
            ]);
            pressure_case("gap", decls, &r[6], &r[3], &r[4], &r[5])
        })
        .collect()
}

/// (9) the rhythm of a doc under pressure: the tier reached overrides the keys it carries.
pub fn tier_cases() -> Vec<Case> {
    let steps = vals(&[
        r#"[{"share":"20%","mode":"once"}]"#,
        r#"[{"share":"20%","threshold":1,"driftUnit":"tool"},{"share":"60%","mode":"dumb","enforce":true}]"#,
        r#"[{"share":"20%","driftUnit":"turn","gap":{"chars":5}}]"#,
        r#"[{"share":"60%","enforce":false,"mode":"smart","threshold":3}]"#,
        r#"[{"share":"20%","mode":"once"},{"share":"60%","enforce":"lock"}]"#,
    ]);
    let memos = vals(&[
        "{}",
        r#"{"a":{"seen":true,"sinceLastCall":1,"turn":0},"b":{"seen":true,"sinceLastCall":1,"turn":0}}"#,
        r#"{"a":{"seen":true,"sinceLastCall":3,"turn":1,"at":0}}"#,
        r#"{"a":{"seen":true,"sinceLastCall":2,"turn":2,"denied":true}}"#,
        r#"{"a":{"seen":true,"sinceLastCall":1,"turn":0,"tier":"20%"}}"#,
        r#"{"a":{"seen":true,"sinceLastCall":1,"turn":0,"tier":"60%"}}"#,
    ]);
    product(&[steps, words(&MODES), vals(&["~", "true"]), memos, nums(&[0.0, 10.0, 30.0]), vals(&["~", "50"]), vals(&["true", "false"])])
        .into_iter()
        .map(|r| pressure_case("tiers", tier_decls(&r[1], &r[2], &r[0]), &r[6], &r[3], &r[4], &r[5]))
        .collect()
}

/// The decls of a (9) case; `tiers` Undefined gives the same doc without pressure ("calm").
pub fn tier_decls(mode: &JsValue, enforce: &JsValue, tiers: &JsValue) -> JsValue {
    o(vec![
        ("a", o(vec![("mode", mode.clone()), ("threshold", JsValue::Number(2.0)), ("driftUnit", s("tool")), ("enforce", enforce.clone()), ("tiers", tiers.clone())])),
        ("b", o(vec![("mode", s("smart")), ("threshold", JsValue::Number(2.0)), ("tiers", tiers.clone())])),
    ])
}

/// The Rust decision of a (9) case with its tiers removed (Node's `calm`).
pub fn calm_of(c: &Case) -> JsValue {
    let a = c.args[1].get("a").expect("doc a");
    let field = |k: &str| a.get(k).cloned().unwrap_or(U);
    let mut args = c.args.clone();
    args[1] = tier_decls(&field("mode"), &field("enforce"), &U);
    rust_decide(&args)
}

/// (6) the two moments of one action, every answer form a harness hands over.
pub fn moment_cases() -> Vec<Case> {
    let answers = vec![
        s("invoice F42 state: posted"),
        s("{\"state\":\"posted\"}"),
        s("{\"posted\":1}"),
        v("{\"content\":[{\"type\":\"text\",\"text\":\"Error: port taken\"}]}"),
        v("{\"file\":{\"content\":\"C:\\\\Deploy\\\\POSTED.txt\"}}"),
        s("\"posted\""),
        JsValue::Number(42.0),
        JsValue::Null,
    ];
    let moments: Vec<JsValue> = std::iter::once(U).chain(answers.into_iter().map(|a| o(vec![("response", a)]))).collect();
    let filters = vals(&["{\"scope\":[\"posted\"]}", "{\"exclude\":[\"error\"]}", "{\"scope\":[[\"posted\"],[\"state\"]]}", "{\"scope\":[\"port\"],\"exclude\":[\"posted\"]}", "~"]);
    let memos = vec![v("{}"), o(vec![("a", entry(1.0, 0.0, None)), ("b", entry(1.0, 0.0, None))])];
    product(&[moments, filters, words(&MODES), vals(&["~", "true"]), memos])
        .into_iter()
        .map(|r| {
            let decls = o(vec![
                ("a", o(vec![("mode", r[2].clone()), ("threshold", JsValue::Number(2.0)), ("driftUnit", s("tool")), ("enforce", r[3].clone()), ("response", r[1].clone())])),
                ("b", o(vec![("mode", s("smart")), ("threshold", JsValue::Number(2.0)), ("driftUnit", s("tool")), ("enforce", r[3].clone())])),
            ]);
            let args = vec![v("{}"), decls, v("[\"a\",\"b\"]"), r[4].clone(), JsValue::Number(3.0), v("{\"a\":\"mcp\",\"b\":\"file\"}"), s("mcp__odoo__call"), U, r[0].clone()];
            decide_case("moment", args, false)
        })
        .collect()
}

/// (6) `category` at the decision: delivered, reported, or left in silence.
pub fn category_decision_cases() -> Vec<Case> {
    product(&[values("category"), sessions()])
        .into_iter()
        .map(|r| {
            let decls = o(vec![("a", o(vec![("mode", s("dumb")), ("category", r[0].clone())]))]);
            let args = vec![v("{}"), decls, v("[\"a\"]"), v("{}"), JsValue::Number(0.0), v("{\"a\":\"file\"}"), s("Bash"), r[1].clone()];
            decide_case("category-decision", args, true)
        })
        .collect()
}
