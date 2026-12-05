//! Deploy and production-drift decisions (ports of `src/deploy-pure.js` and of
//! `deployedDriftVerdict`, `deployedArgument`, `declaredHostPresence`, `normalizeAddress` in
//! `src/doctor-wiring-pure.js`). "I could not measure" is never "it matches": an unmeasured
//! comparison refuses a deploy and is named, never assumed healthy.

use ctxroute_jsops::{join, strict_equals, to_js_string, truthy};
use ctxroute_jsvalue::{JsStr, JsValue, object, quote};

pub const REASONS: [&str; 3] = ["dirty-tree", "red-suite", "unmeasured"];
pub const DEPLOYED_FLAG: &str = "--deployed";

fn s(t: &str) -> JsValue {
    JsValue::from(t)
}

/// `{ action: refuse | nothing | copy, ... }`.
pub fn plan_deploy(facts: &JsValue) -> JsValue {
    let dirty = facts.field("dirtyPaths").items();
    if !dirty.is_empty() {
        let detail = format!(
            "the working tree is not clean ({} path(s): {}) \u{2014} a deploy copies the WORKING TREE, so an uncommitted change would ship silently unreviewed.",
            dirty.len(),
            join(dirty, &", ".into())
        );
        return object(vec![("action", s("refuse")), ("reason", s("dirty-tree")), ("detail", s(&detail))]);
    }
    if !truthy(facts.field("suiteOk")) {
        return object(vec![("action", s("refuse")), ("reason", s("red-suite")), ("detail", s("the test suite is RED \u{2014} a deploy never ships bytes the suite itself refuses to vouch for."))]);
    }
    let verdict = facts.field("verdict");
    let state = verdict.field("state");
    if !truthy(verdict) || is(state, "unmeasured") {
        return object(vec![
            ("action", s("refuse")),
            ("reason", s("unmeasured")),
            ("detail", s("the deployed-drift verdict is UNMEASURED \u{2014} \"I could not measure\" is never \"it matches\", so a deploy never proceeds on an unmeasured comparison.")),
        ]);
    }
    if is(state, "match") {
        return object(vec![("action", s("nothing"))]);
    }
    object(vec![("action", s("copy")), ("paths", verdict.field("paths").clone())])
}

fn is(v: &JsValue, word: &str) -> bool {
    v.as_str().is_some_and(|t| *t == JsStr::from(word))
}

/// `{ state: unmeasured | match | drift, count?, paths? }`.
pub fn deployed_drift_verdict(entries: &JsValue) -> JsValue {
    let list = match entries.as_array() {
        Some(l) if !l.is_empty() => l,
        _ => return object(vec![("state", s("unmeasured"))]),
    };
    let drifted: Vec<JsValue> = list.iter().filter(|e| !strict_equals(e.field("deployedHash"), e.field("repoHash"))).map(|e| e.field("relPath").clone()).collect();
    let count = JsValue::Number(list.len() as f64);
    if drifted.is_empty() {
        return object(vec![("state", s("match")), ("count", count)]);
    }
    object(vec![("state", s("drift")), ("count", count), ("paths", JsValue::Array(drifted))])
}

fn refuse_deployed(value: &JsValue, why: &str) -> String {
    format!(
        "ctxroute REFUSED: the launch argument \"{DEPLOYED_FLAG}\" is {why} \u{2014} received {}. It must be followed by ONE ABSOLUTE path to the directory serving production. A relative one would be resolved against a working directory this doctor does not control, so two runs would silently compare against two different copies \u{2014} nothing would be measured at all, while looking measured. Fix the argument, or remove \"{DEPLOYED_FLAG}\" to skip this measurement: an unmeasured drift is NAMED (the doctor's reduced-measurement notice), never silently assumed healthy.",
        quote(value)
    )
}

/// The absolute production directory after `--deployed`, `Ok(None)` when the flag is absent.
pub fn deployed_argument(argv: &JsValue, is_absolute: &dyn Fn(&JsStr) -> bool) -> Result<Option<JsStr>, String> {
    let Some(list) = argv.as_array() else { return Ok(None) };
    let flag = s(DEPLOYED_FLAG);
    let Some(i) = list.iter().position(|a| strict_equals(a, &flag)) else { return Ok(None) };
    if list.iter().rposition(|a| strict_equals(a, &flag)) != Some(i) {
        return Err(refuse_deployed(&flag, "declared MORE THAN ONCE"));
    }
    let next = list.get(i + 1).unwrap_or(&JsValue::Undefined);
    let Some(text) = next.as_str().filter(|t| !t.is_empty()) else { return Err(refuse_deployed(next, "followed by no address at all")) };
    if text.starts_with(&"-".into()) {
        return Err(refuse_deployed(next, "followed by another FLAG instead of an address"));
    }
    if !is_absolute(text) {
        return Err(refuse_deployed(next, "a RELATIVE path"));
    }
    Ok(Some(text.clone()))
}

/// `String(a ?? '').toLowerCase().split('%')[0]`.
pub fn normalize_address(a: &JsValue) -> JsStr {
    let text = if matches!(a, JsValue::Undefined | JsValue::Null) { JsStr::new() } else { to_js_string(a) };
    let lower = text.to_lower_case();
    lower.split(&"%".into()).into_iter().next().unwrap_or_default()
}

fn ipv4_literal(t: &str) -> bool {
    let parts: Vec<&str> = t.split('.').collect();
    parts.len() == 4 && parts.iter().all(|p| (1..=3).contains(&p.len()) && p.bytes().all(|b| b.is_ascii_digit()))
}

/// Is the declared listening host one of this machine's addresses? A NAME is the resolver's
/// business, never ours: `unmeasured`.
pub fn declared_host_presence(o: &JsValue) -> JsValue {
    let host = normalize_address(if truthy(o) { o.field("host") } else { o });
    let raw = if truthy(o) { o.field("localAddresses").items() } else { &[] };
    let available: Vec<JsStr> = raw.iter().map(normalize_address).filter(|a| !a.is_empty()).collect();
    let h = JsValue::String(host.clone());
    let unmeasured = |reason: &str| object(vec![("state", s("unmeasured")), ("host", h.clone()), ("reason", s(reason))]);
    if host.is_empty() {
        return unmeasured("no address was declared to compare");
    }
    if !ipv4_literal(&host.to_utf8_lossy()) && !host.includes(&":".into()) {
        return unmeasured("the declared host is a NAME, and a name is the resolver's business, never ours");
    }
    if available.is_empty() {
        return unmeasured("no local address could be read from this machine");
    }
    if available.contains(&host) {
        return object(vec![("state", s("present")), ("host", h)]);
    }
    object(vec![("state", s("absent")), ("host", h), ("available", JsValue::Array(available.into_iter().map(JsValue::String).collect()))])
}
