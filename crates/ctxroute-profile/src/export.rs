//! The tables as the Node modules export them (`module.exports`), for the differential and for
//! any tool that prints them: one JsValue per module, keys in the Node declaration order.

use crate::harness::{AFTER_ANSWER, CHARS_PER_TOKEN, DEFAULT_PROFILE, Fact, HOOK_OUTPUT_BUDGET, HOOK_TIMEOUT_DEFAULTS, IDENTITY, MOD_OUTPUT_BUDGET, WRAP_UP};
use crate::{DERIVED_NAMES, DERIVED_OBSERVABLES, ROUTES};
use ctxroute_jsvalue::JsValue;
use ctxroute_jsvalue::{object};

fn words(list: &[&str]) -> JsValue {
    JsValue::Array(list.iter().map(|w| JsValue::from(*w)).collect())
}

fn fact(f: Fact) -> JsValue {
    match f {
        Fact::Value(n) => JsValue::Number(f64::from(n)),
        Fact::Absent => JsValue::from(crate::ABSENT),
        Fact::Unmeasured => JsValue::from(crate::UNMEASURED),
    }
}

/// `require('./src/harness-profile.js')`.
pub fn harness_profile_value() -> JsValue {
    let p = &DEFAULT_PROFILE;
    let profile = object(vec![("pathKeys", words(p.path_keys)), ("patchTools", words(p.patch_tools)), ("commandKeys", words(p.command_keys)), ("contentKeys", words(p.content_keys))]);
    let timeouts = HOOK_TIMEOUT_DEFAULTS.iter().map(|t| {
        let events = t.events.iter().map(|(e, s)| (*e, JsValue::Number(f64::from(*s)))).collect();
        (t.harness, object(vec![("command", fact(t.command)), ("http", fact(t.http)), ("events", object(events))]))
    });
    let after = AFTER_ANSWER.iter().map(|a| {
        (a.harness, object(vec![("eventField", a.event_field.into()), ("event", a.event.into()), ("responseField", a.response_field.into())]))
    });
    let wrap = WRAP_UP.iter().map(|w| {
        let sensor = w.sensor.map_or(JsValue::from(crate::ABSENT), |(k, p, e)| object(vec![("kind", k.into()), ("plugin", p.into()), ("event", e.into())]));
        let f = &w.forcing;
        let forcing = object(vec![("decisionField", f.decision_field.into()), ("blockValue", f.block_value.into()), ("reasonField", f.reason_field.into()), ("noticeField", f.notice_field.into())]);
        let touch = w.touch.map_or(JsValue::from(crate::ABSENT), |t| object(vec![("pathParams", words(t))]));
        (w.harness, object(vec![("sensor", sensor), ("forcing", forcing), ("touch", touch)]))
    });
    object(vec![
        ("DEFAULT_PROFILE", profile),
        ("HOOK_TIMEOUT_DEFAULTS", object(timeouts.collect())),
        ("HOOK_OUTPUT_BUDGET", object(HOOK_OUTPUT_BUDGET.iter().map(|(h, f)| (*h, fact(*f))).collect())),
        ("MOD_OUTPUT_BUDGET", object(MOD_OUTPUT_BUDGET.iter().map(|(h, n)| (*h, JsValue::Number(f64::from(*n)))).collect())),
        ("AFTER_ANSWER", object(after.collect())),
        ("WRAP_UP", object(wrap.collect())),
        ("IDENTITY", identity_value()),
        ("CHARS_PER_TOKEN", object(CHARS_PER_TOKEN.iter().map(|(h, r)| (*h, JsValue::Number(*r))).collect())),
        ("ABSENT", crate::ABSENT.into()),
        ("UNMEASURED", crate::UNMEASURED.into()),
    ])
}

/// The registry with each witness CALLED (a function cannot cross the wire), and the names.
pub fn derived_value() -> JsValue {
    let list = DERIVED_OBSERVABLES.iter().map(|o| {
        let (command, pattern) = (o.witness)();
        object(vec![("name", o.name.into()), ("from", o.from.into()), ("witness", object(vec![("command", command.into()), ("pattern", pattern.into())]))])
    });
    object(vec![("DERIVED_OBSERVABLES", JsValue::Array(list.collect())), ("DERIVED_NAMES", words(&DERIVED_NAMES))])
}

/// `routes()`.
pub fn routes_value() -> JsValue {
    let r = &ROUTES;
    object(vec![("gate", r.gate.into()), ("mod", r.r#mod.into()), ("purge", r.purge.into()), ("turn", r.turn.into()), ("emit", r.emit.into())])
}

/// `harness-profile.IDENTITY`: per harness id, where its payload writes an agent's identity.
pub fn identity_value() -> JsValue {
    object(
        IDENTITY
            .iter()
            .map(|i| (i.harness, object(vec![("idField", i.id_field.into()), ("typeField", i.type_field.into()), ("sendsAgentId", JsValue::Bool(i.sends_agent_id))])))
            .collect(),
    )
}
