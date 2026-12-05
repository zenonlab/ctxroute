//! The `wrapUp` settings (port of `settingsOf` in `src/wrap-up-pure.js`): opt-in, every key
//! checked, and ANY problem turns the whole option OFF with its problems named. A half-valid
//! option is refused whole: a wrap-up that fires with a default the operator never chose is a
//! wrap-up nobody can reason about.

use ctxroute_jsvalue::{Indent, JsObject, JsValue, stringify};

use crate::js::{int_in, is_plain, n, s};
use ctxroute_jsvalue::{object};

pub const JUDGE_CONTRACT_VERSION: f64 = 2.0;
pub const MAX_JUDGE_TIMEOUT_SECONDS: f64 = 540.0;
pub const DEFAULT_AT_PERCENT: f64 = 70.0;
pub const DEFAULT_MAX_NUDGES: f64 = 3.0;
pub const DEFAULT_JUDGE_TIMEOUT_SECONDS: f64 = 120.0;

pub fn default_message() -> String {
    [
        "Your context window is {percent}% full: it will be compacted soon, and what you learned in this session will be summarised away.",
        "Before stopping, write that knowledge down where the next context will find it:",
        "- the injectable docs of every file you created or changed (an invariant, a trap, a contract),",
        "- every skill that covers what you changed (the project's and its components'), when it moves their structure, contracts or rules,",
        "- the memory of what you did, decided and left open,",
        "- the regression tests for every behaviour you built or fixed.",
        "Check every claim against the code before you write it: a wrong doc is re-injected for months.",
    ]
    .join("\n")
}

fn off(problems: Vec<String>) -> JsValue {
    object(vec![
        ("enabled", JsValue::Bool(false)),
        ("atPercent", n(DEFAULT_AT_PERCENT)),
        ("maxNudges", n(DEFAULT_MAX_NUDGES)),
        ("judgeTimeoutSeconds", n(DEFAULT_JUDGE_TIMEOUT_SECONDS)),
        ("message", JsValue::Null),
        ("messageFile", JsValue::Null),
        ("judges", JsValue::Object(JsObject::new())),
        ("problems", JsValue::Array(problems.iter().map(|p| s(p)).collect())),
    ])
}

fn is_argv(v: &JsValue) -> bool {
    v.as_array().is_some_and(|a| !a.is_empty() && a.iter().all(|x| x.as_str().is_some_and(|t| !t.is_empty())))
}

/// The settings object Node's `settingsOf` returns, same keys in the same order.
pub fn settings_of(raw: &JsValue) -> JsValue {
    if matches!(raw, JsValue::Undefined | JsValue::Null) {
        return off(Vec::new());
    }
    if !is_plain(raw) {
        return off(vec!["`wrapUp` must be an object".into()]);
    }
    let mut problems: Vec<String> = Vec::new();
    let mut pick = |key: &str, ok: &dyn Fn(&JsValue) -> bool, fallback: JsValue, rule: &str| -> JsValue {
        let v = raw.field(key);
        if matches!(v, JsValue::Undefined) {
            return fallback;
        }
        if ok(v) {
            return v.clone();
        }
        problems.push(format!("`wrapUp.{key}` {rule}, got {}", stringify(v, Indent::None).unwrap_or_default()));
        fallback
    };
    let enabled = pick("enabled", &|v| matches!(v, JsValue::Bool(_)), JsValue::Bool(false), "must be true or false");
    let at = pick("atPercent", &|v| int_in(v, 1.0, 99.0), n(DEFAULT_AT_PERCENT), "must be an integer from 1 to 99");
    let max = pick("maxNudges", &|v| int_in(v, 1.0, 20.0), n(DEFAULT_MAX_NUDGES), "must be an integer from 1 to 20");
    let timeout = pick(
        "judgeTimeoutSeconds",
        &|v| int_in(v, 1.0, MAX_JUDGE_TIMEOUT_SECONDS),
        n(DEFAULT_JUDGE_TIMEOUT_SECONDS),
        &format!("must be an integer from 1 to {MAX_JUDGE_TIMEOUT_SECONDS}"),
    );
    let message = pick("message", &|v| v.as_str().is_some_and(|t| !t.trim().is_empty()), JsValue::Null, "must be a non-empty string");
    let file = pick("messageFile", &|v| v.as_str().is_some_and(|t| !t.is_empty()), JsValue::Null, "must be a non-empty path");
    let judges = pick("judges", &is_plain, JsValue::Object(JsObject::new()), "must be an object of named judges");
    if !matches!(message, JsValue::Null) && !matches!(file, JsValue::Null) {
        problems.push("`wrapUp.message` and `wrapUp.messageFile` are exclusive: one message, one source".into());
    }
    for (name, judge) in judges.as_object().map(|o| o.iter().collect::<Vec<_>>()).unwrap_or_default() {
        if !is_plain(judge) || !is_argv(judge.field("command")) {
            problems.push(format!("judge `{name}` needs a `command`: a non-empty list of non-empty strings, the program then its arguments"));
        }
    }
    if !problems.is_empty() {
        return off(problems);
    }
    object(vec![
        ("enabled", enabled),
        ("atPercent", at),
        ("maxNudges", max),
        ("judgeTimeoutSeconds", timeout),
        ("message", message),
        ("messageFile", file),
        ("judges", judges),
        ("problems", JsValue::Array(Vec::new())),
    ])
}
