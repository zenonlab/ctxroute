//! THE setting registry: a behaviour key that cascades is declared ONCE, here (form, what a
//! stage offers, its global key per source, its framework default, its meaning at start).
//! KNOWN keys, the MCP keys, the form validation, `pose_settings` and the cascade derive from it.
//! WARNING: the independent models (language and cadence specs) must NEVER read this table: a
//! judge reading the engine's data agrees with it by construction.

use crate::forms::response_form_error;
use ctxroute_jsops::{includes, is_integer, prop, to_js_string, truthy};
use ctxroute_jsvalue::{JsObject, JsStr, JsValue, quote};

pub const MODES: [&str; 3] = ["dumb", "once", "smart"];
pub const DRIFT_UNITS: [&str; 2] = ["tool", "turn"];

const NO_CADENCE_AT_START: &str = "a session doc has no cadence: it is delivered once to each context, when it starts";

/// A framework (stage 4) value.
#[derive(Clone, Copy, Debug)]
pub enum Framework {
    Text(&'static str),
    Number(f64),
    Bool(bool),
    EmptyList,
    Null,
}

impl Framework {
    pub fn value(self) -> JsValue {
        match self {
            Framework::Text(s) => JsValue::from(s),
            Framework::Number(n) => JsValue::Number(n),
            Framework::Bool(b) => JsValue::Bool(b),
            Framework::EmptyList => JsValue::Array(Vec::new()),
            Framework::Null => JsValue::Null,
        }
    }
}

/// One setting. `global` is None when the setting has NO global stage at all.
pub struct Setting {
    pub name: &'static str,
    pub valid: fn(&JsValue) -> bool,
    pub take: Option<fn(&JsValue) -> JsValue>,
    pub form_error: fn(&JsValue) -> String,
    pub global: Option<fn(&str) -> Option<&'static str>>,
    /// (source, value); the source `""` stands for every other source.
    pub framework: &'static [(&'static str, Framework)],
    pub inline_json: bool,
    /// None: the setting means something in a session doc; Some(reason) otherwise.
    pub at_start: Option<&'static str>,
}

fn words(list: &[&str]) -> Vec<JsValue> {
    list.iter().map(|w| JsValue::from(*w)).collect()
}

fn category_take(v: &JsValue) -> JsValue {
    ctxroute_category::take_declaration(v).map_or(JsValue::Undefined, |groups| {
        JsValue::Array(groups.into_iter().map(|g| JsValue::Array(g.into_iter().map(JsValue::String).collect())).collect())
    })
}

fn category_error(v: &JsValue) -> String {
    let e = ctxroute_category::declaration_error(v).unwrap_or_else(|| "null".into());
    format!("`category` {e} \u{2014} it would restrict the doc to a fact that never exists, i.e. mute it forever")
}

/// The registry, in its declaration order (the order KNOWN keys and errors follow).
pub const REGISTRY: [Setting; 9] = [
    Setting {
        name: "mode",
        valid: |v| includes(&words(&MODES), v),
        take: None,
        form_error: |v| format!("`mode` invalid: {} (expected: {})", to_js_string(v), MODES.join("|")),
        global: Some(|source| (source != "skill").then_some("mode")),
        framework: &[("skill", Framework::Text("once")), ("", Framework::Text("smart"))],
        inline_json: false,
        at_start: Some(NO_CADENCE_AT_START),
    },
    Setting {
        name: "threshold",
        valid: |v| is_integer(v) && v.as_f64().is_some_and(|n| n >= 1.0),
        take: None,
        form_error: |v| format!("`threshold` must be an integer >= 1 (received: {})", quote(v)),
        global: Some(|_| Some("defaultThreshold")),
        framework: &[("", Framework::Number(4.0))],
        inline_json: false,
        at_start: Some(NO_CADENCE_AT_START),
    },
    Setting {
        name: "driftUnit",
        valid: |v| includes(&words(&DRIFT_UNITS), v),
        take: None,
        form_error: |v| format!("`driftUnit` invalid: {} (expected: {})", to_js_string(v), DRIFT_UNITS.join("|")),
        global: Some(|_| Some("defaultDriftUnit")),
        framework: &[("", Framework::Text("tool"))],
        inline_json: false,
        at_start: Some(NO_CADENCE_AT_START),
    },
    Setting {
        name: "enforce",
        valid: |v| matches!(v, JsValue::Bool(_)),
        take: None,
        form_error: |_| "`enforce` must be true or false \u{2014} `\"lock\"` exists only inside a tier (`tiers`): outside one, nothing would ever release it".into(),
        global: None,
        framework: &[("", Framework::Bool(false))],
        inline_json: false,
        at_start: Some("there is nothing to refuse: no tool call exists when a context starts"),
    },
    Setting {
        name: "category",
        valid: |v| ctxroute_category::declaration_error(v).is_none(),
        take: Some(category_take),
        form_error: category_error,
        global: None,
        framework: &[("", Framework::EmptyList)],
        inline_json: false,
        at_start: None,
    },
    Setting {
        name: "response",
        valid: |v| response_form_error(v).is_none(),
        take: None,
        form_error: |v| response_form_error(v).unwrap_or_else(|| "null".into()),
        global: None,
        framework: &[("", Framework::Null)],
        inline_json: true,
        at_start: Some("no tool has answered when a context starts"),
    },
    Setting {
        name: "cost",
        valid: |v| ctxroute_cost::form_error(v, "cost").is_none(),
        take: None,
        form_error: |v| ctxroute_cost::form_error(v, "cost").unwrap_or_else(|| "null".into()),
        global: None,
        framework: &[("", Framework::Null)],
        inline_json: true,
        at_start: Some("nothing has been delivered yet when a context starts"),
    },
    Setting {
        name: "gap",
        valid: |v| ctxroute_cost::gap_form_error(v).is_none(),
        take: None,
        form_error: |v| ctxroute_cost::gap_form_error(v).unwrap_or_else(|| "null".into()),
        global: Some(|_| Some("defaultGap")),
        framework: &[("", Framework::Null)],
        inline_json: true,
        at_start: Some(NO_CADENCE_AT_START),
    },
    Setting {
        name: "tiers",
        valid: |v| tiers_form_error(v).is_none(),
        take: None,
        form_error: |v| tiers_form_error(v).unwrap_or_else(|| "null".into()),
        global: Some(|_| Some("defaultTiers")),
        framework: &[("", Framework::Null)],
        inline_json: true,
        at_start: Some(NO_CADENCE_AT_START),
    },
];

/// The settings a tier may change: its RHYTHM, never its triggers nor its arming.
pub const TIER_SETTINGS: [&str; 5] = ["mode", "threshold", "driftUnit", "gap", "enforce"];

/// The `enforce` value admitted ONLY inside a tier: refuse until the doc is delivered.
pub const LOCK: &str = "lock";

/// The refusal of a malformed `tiers`, None when well formed. WARNING: the order of the checks is
/// the oracle's (`frontmatter.tiersFormError`): the FIRST fault is the one reported.
pub fn tiers_form_error(v: &JsValue) -> Option<String> {
    let list = v.as_array().filter(|l| !l.is_empty());
    let Some(list) = list else {
        return Some("`tiers` must be a NON-EMPTY inline JSON list, e.g. tiers: [{\"share\": \"60%\", \"mode\": \"once\"}]".into());
    };
    // One set lookup per tier (the bits of a share > 0, never NaN nor -0): linear in the tiers.
    let mut shares: std::collections::HashSet<u64> = std::collections::HashSet::with_capacity(list.len());
    for tier in list {
        let Some(obj) = tier.as_object() else {
            return Some("`tiers`: each tier is an object {\"share\": \"N%\", <rhythm settings>}".into());
        };
        let Some(at) = ctxroute_cost::percent(tier.get("share")) else {
            return Some("`tiers`: each tier needs `share`, a percentage of the compaction window \"N%\" with 0 < N <= 100".into());
        };
        if !shares.insert(at.to_bits()) {
            return Some("`tiers`: two tiers at the same share \u{2014} which one rules would be ambiguous".into());
        }
        for (k, value) in obj.iter() {
            let key = k.to_utf8_lossy();
            let key = key.as_str();
            if key == "share" {
                continue;
            }
            if key == "tiers" {
                return Some("`tiers`: a tier cannot hold tiers \u{2014} one level of pressure, never nested".into());
            }
            if key == "inject" {
                return Some("`tiers`: `inject` is refused in a tier \u{2014} a tier changes a RHYTHM, it never disarms a doc (its knowledge would vanish under pressure)".into());
            }
            if crate::validate::TRIGGERS.contains(&key) || key == "mcp" {
                return Some(format!("`tiers`: `{key}` is a trigger \u{2014} a tier changes WHEN a selected doc comes back, never WHICH docs are selected"));
            }
            if !TIER_SETTINGS.contains(&key) {
                return Some(format!("`tiers`: `{key}` is not a rhythm setting (admitted: share, {})", TIER_SETTINGS.join(", ")));
            }
            if key == "enforce" && value.as_str().is_some_and(|t| t.to_utf8_lossy() == LOCK) {
                continue;
            }
            let s = setting(key).expect("a TIER_SETTINGS word is a registry setting");
            if !(s.valid)(value) {
                return Some(format!("`tiers`: {}", (s.form_error)(value)));
            }
        }
    }
    None
}

/// The setting named `name`, if it is one.
pub fn setting(name: &str) -> Option<&'static Setting> {
    REGISTRY.iter().find(|s| s.name == name)
}

/// Is this key read as inline JSON by the parser?
pub fn is_inline_json(name: &str) -> bool {
    setting(name).is_some_and(|s| s.inline_json)
}

/// The value a cascade stage offers for `name`, or Undefined (absent or invalid: go down).
pub fn take_setting(name: &str, raw: &JsValue) -> JsValue {
    let Some(s) = setting(name) else { return JsValue::Undefined };
    match s.take {
        Some(take) => take(raw),
        None if (s.valid)(raw) => raw.clone(),
        None => JsValue::Undefined,
    }
}

/// THE one `declFor` body: poses what the author declared, RAW; resolves nothing.
pub fn pose_settings(entry: &JsValue) -> JsObject {
    let mut decl = JsObject::new();
    for s in &REGISTRY {
        let raw = if truthy(entry) { prop(entry, &JsStr::from(s.name)) } else { JsValue::Undefined };
        if take_setting(s.name, &raw) != JsValue::Undefined {
            decl.insert(s.name.into(), raw);
        }
    }
    decl
}

/// The form errors of every declared setting, then the contradictions between settings.
pub fn setting_errors(data: &JsObject) -> Vec<String> {
    let mut errs: Vec<String> = REGISTRY
        .iter()
        .filter_map(|s| data.get_ascii(s.name).filter(|v| !(s.valid)(v)).map(|v| (s.form_error)(v)))
        .collect();
    let get = |k: &str| data.get_ascii(k);
    let enforced = get("enforce") == Some(&JsValue::Bool(true));
    let has = |k: &str| get(k).is_some();
    if has("cost") && has("response") {
        errs.push("`cost` contradicts `response` \u{2014} the volume is read BEFORE the action, a doc waiting for the answer is decided AFTER it: drop one of the two".into());
    }
    if has("gap") && has("response") {
        errs.push("`gap` contradicts `response` \u{2014} the distance is measured BEFORE the action, a doc waiting for the answer is decided AFTER it: drop one of the two".into());
    }
    if has("tiers") && has("response") {
        errs.push("`tiers` contradicts `response` \u{2014} the pressure is read BEFORE the action, a doc waiting for the answer is decided AFTER it: drop one of the two".into());
    }
    if enforced && has("response") {
        errs.push("`enforce: true` contradicts `response` \u{2014} a doc decided AFTER the tool answered cannot refuse that action, and an answer is content no one controls: drop one of the two".into());
    }
    errs
}
