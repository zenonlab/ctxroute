//! Judges' runs to verdicts, verdicts to a decision, the decision to the refusal text, and the
//! report eviction (ports of `verdictOf`, `decide`, `reasonOf`, `reportsToEvict`).
//! WARNING: it never traps a session: past `maxNudges` it RELEASES, and a judge that cannot answer
//! settles the session with a notice instead of holding it.

use ctxroute_jsops::{locale_compare, to_js_string, truthy};
use ctxroute_jsvalue::{JsStr, JsValue, parse};

use crate::js::{is_plain, js, n, plain_or_empty, s, spread_with};
use ctxroute_jsvalue::{object};

pub const MAX_REPORTS: usize = 64;

fn or_empty_text(v: &JsValue) -> JsStr {
    if truthy(v) { to_js_string(v).trim() } else { JsStr::new() }
}

fn verdict(name: &JsValue, status: &str, text: JsStr) -> JsValue {
    object(vec![("name", name.clone()), ("status", s(status)), ("text", js(text))])
}

/// The findings of a judge's structured stdout, one line each, or `None` when it is not that shape.
fn findings_text(out: &JsStr) -> Option<JsStr> {
    let parsed = parse(out).ok()?;
    let list = parsed.field("findings").as_array().filter(|_| is_plain(&parsed))?;
    let lines: Vec<String> = list
        .iter()
        .filter(|f| is_plain(f))
        .map(|f| {
            let severity = f.field("severity");
            let file = f.field("file");
            let message = f.field("message");
            let sev = if truthy(severity) { format!("[{}] ", to_js_string(severity)) } else { String::new() };
            let path = if truthy(file) { format!("{}: ", to_js_string(file)) } else { String::new() };
            let msg = if truthy(message) { to_js_string(message).to_string() } else { String::new() };
            format!("- {sev}{path}{msg}")
        })
        .collect();
    Some(JsStr::from(lines.join("\n")))
}

pub fn verdict_of(run: &JsValue) -> JsValue {
    let name = run.field("name");
    let spawn = run.field("spawnError");
    if truthy(spawn) {
        return verdict(name, "broken", JsStr::from(format!("could not start: {}", to_js_string(spawn))));
    }
    if truthy(run.field("timedOut")) {
        return verdict(name, "broken", "overran its time bound and was stopped".into());
    }
    let code = run.field("exitCode");
    if matches!(code, JsValue::Number(c) if *c == 0.0) {
        return verdict(name, "pass", JsStr::new());
    }
    let out = or_empty_text(run.field("stdout"));
    let text = match findings_text(&out) {
        Some(t) => t,
        None if !out.is_empty() => out,
        None => or_empty_text(run.field("stderr")),
    };
    let text = if text.is_empty() { JsStr::from(format!("exited with code {}", to_js_string(code))) } else { text };
    verdict(name, "fail", text)
}

fn names(list: &[&JsValue], with_text: bool, sep: &str) -> String {
    let one = |v: &&JsValue| {
        let name = to_js_string(v.field("name"));
        if with_text { format!("{name} ({})", to_js_string(v.field("text"))) } else { name.to_string() }
    };
    list.iter().map(one).collect::<Vec<_>>().join(sep)
}

/// `{ action: allow | block, nextState, failing, broken, notice }`.
pub fn decide(settings: &JsValue, state: &JsValue, verdicts: &JsValue) -> JsValue {
    let base = plain_or_empty(state);
    let nudges = match base.get(&"nudges".into()) {
        Some(v @ JsValue::Number(x)) if ctxroute_jsops::is_integer(v) => x.max(0.0) + 0.0,
        _ => 0.0,
    };
    let all: Vec<&JsValue> = verdicts.as_array().map(|a| a.iter().collect()).unwrap_or_default();
    let of = |status: &str| -> Vec<&JsValue> { all.iter().copied().filter(|v| v.field("status").as_str().is_some_and(|t| *t == JsStr::from(status))).collect() };
    let (failing, broken) = (of("fail"), of("broken"));
    let list = |l: &[&JsValue]| JsValue::Array(l.iter().map(|v| (*v).clone()).collect());
    let answer = |action: &str, next: JsValue, notice: JsValue| {
        object(vec![("action", s(action)), ("nextState", next), ("failing", list(&failing)), ("broken", list(&broken)), ("notice", notice)])
    };
    let settle = |notice: Option<String>| answer("allow", spread_with(&base, vec![("settled", JsValue::Bool(true))]), notice.map_or(JsValue::Null, |t| s(&t)));
    let block = |count: f64| answer("block", spread_with(&base, vec![("nudges", n(count))]), JsValue::Null);
    let max = settings.field("maxNudges");
    if matches!(max, JsValue::Number(m) if nudges >= *m) {
        let still = if failing.is_empty() { String::new() } else { format!(" (still failing: {})", names(&failing, false, ", ")) };
        return settle(Some(format!("ctxroute wrapUp: released after {} nudge(s) without a passing verdict{still}.", to_js_string(&n(nudges)))));
    }
    if all.is_empty() {
        return if nudges > 0.0 { settle(None) } else { block(1.0) };
    }
    if !failing.is_empty() {
        return block(nudges + 1.0);
    }
    if !broken.is_empty() {
        return settle(Some(format!("ctxroute wrapUp: judge(s) could not answer, session not held: {}.", names(&broken, true, "; "))));
    }
    settle(None)
}

/// `{ reason, overflow }`: the message with `{percent}` filled and every failing or broken judge's
/// text; past `budget` UTF-16 units it is cut and points at the full report instead.
pub fn reason_of(message: &JsValue, percent: &JsValue, failing: &JsValue, broken: &JsValue, budget: f64, report_path: &JsValue) -> JsValue {
    let mut full = JsStr::join(&to_js_string(message).split(&"{percent}".into()), &to_js_string(percent)).to_string();
    let sections = |list: &JsValue, title: &str| -> String {
        list.as_array()
            .unwrap_or(&[])
            .iter()
            .map(|v| format!("\n\n## Judge `{}` {title}\n{}", to_js_string(v.field("name")), to_js_string(v.field("text"))))
            .collect()
    };
    full.push_str(&sections(failing, "says the work is not done"));
    full.push_str(&sections(broken, "could not answer"));
    let full = JsStr::from(full);
    let length = full.len() as f64;
    if length <= budget {
        return object(vec![("reason", js(full)), ("overflow", JsValue::Null)]);
    }
    let tail = JsStr::from(format!(
        "\n\n[The full report ({} characters) is in {} \u{2014} read it before going on.]",
        to_js_string(&n(length)),
        to_js_string(report_path)
    ));
    let keep = (budget - tail.len() as f64).max(0.0);
    let keep = if keep.is_nan() { 0 } else { keep.min(length).trunc() as i64 };
    let mut reason = full.slice(0, Some(keep));
    reason.push_str(&tail);
    object(vec![("reason", js(reason)), ("overflow", js(full))])
}

/// The report names to delete: newest first by mtime (name order on a tie), everything past
/// `max`, oldest first.
pub fn reports_to_evict(entries: &JsValue, max: usize) -> Vec<JsStr> {
    let mut list: Vec<(f64, JsStr)> = entries
        .as_array()
        .unwrap_or(&[])
        .iter()
        .map(|e| (e.field("mtimeMs").as_f64().unwrap_or(f64::NAN), e.field("name").as_str().cloned().unwrap_or_default()))
        .collect();
    list.sort_by(|a, b| {
        let d = b.0 - a.0;
        if d != 0.0 && !d.is_nan() { d.partial_cmp(&0.0).unwrap_or(std::cmp::Ordering::Equal) } else { locale_compare(a.1.units(), b.1.units()) }
    });
    list.into_iter().skip(max).map(|(_, name)| name).rev().collect()
}
