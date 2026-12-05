//! `render(a, res, diag, config)` and the `--json` report of `tools/explain.js`, line for line.

use ctxroute_gate::resolve_setting;
use ctxroute_jsops::prop;
use ctxroute_jsvalue::{Indent, JsStr, JsValue, object, stringify};
use ctxroute_match::response_values;

use crate::args::Args;
use crate::diagnose::Diag;
use crate::{Verdict, json, text};

/// `--json`.
pub fn json_report(a: &Args, res: &Verdict, diag: Option<&Diag>) -> String {
    let diagnostic = diag.map_or(JsValue::Null, |d| {
        object(vec![
            ("doc", JsValue::from(d.doc.as_str())),
            ("injects", JsValue::Bool(d.injects)),
            ("motif", JsValue::from(d.motif.as_str())),
            ("trap", d.trap.as_deref().map_or(JsValue::Null, JsValue::from)),
            ("detail", d.detail.clone().unwrap_or(JsValue::Null)),
        ])
    });
    let report = object(vec![
        ("payload", object(vec![("toolName", JsValue::from(a.tool_name.as_str())), ("toolInput", a.tool_input.clone()), ("after", a.after.clone().unwrap_or(JsValue::Null))])),
        ("inject", JsValue::texts(&res.decision.inject)),
        ("decision", JsValue::from(res.decision.decision)),
        ("matched", JsValue::texts(&res.matched)),
        ("pressure", res.pressure.as_deref().map_or(JsValue::Null, JsValue::from)),
        ("tiers", JsValue::Object(res.tiers.iter().fold(ctxroute_jsvalue::JsObject::new(), |mut o, (d, t)| { o.insert(d.clone(), t.clone()); o }))),
        ("diagnostic", diagnostic),
    ]);
    stringify(&report, Indent::Spaces(2)).unwrap_or_default()
}

fn names(docs: &[JsStr]) -> String {
    docs.iter().map(JsStr::to_utf8_lossy).collect::<Vec<_>>().join(", ")
}

/// The text report; `Err` where Node throws (an absent `--response` value has no JSON to cut).
pub fn text_report(a: &Args, res: &Verdict, diag: Option<&Diag>, config: &JsValue) -> Result<String, String> {
    let mut l: Vec<String> = vec!["PAYLOAD".into()];
    l.push(format!("  tool   : {}", if a.tool_name.is_empty() { "(none)" } else { &a.tool_name }));
    l.push(format!("  params : {}", json(&a.tool_input)));
    if let Some(after) = &a.after {
        let Some(shown) = stringify(after.field("response"), Indent::None) else {
            return Err("Cannot read properties of undefined (reading 'slice')".into());
        };
        let units = JsStr::from(shown.as_str());
        let cut = JsStr::from_units(units.units().iter().take(200).copied().collect());
        l.push(format!("  moment : AFTER the tool answered \u{2014} response = {}", cut.to_utf8_lossy()));
    }
    let cwd = a.cwd.as_deref().unwrap_or("undefined");
    l.push(format!("  cwd    : {cwd}{}", if a.cwd_from_flag { "   (from --cwd)" } else { "   (DEFAULTED to process.cwd() \u{2014} pass --cwd to replay a recorded payload)" }));
    l.push(String::new());
    if let Some(d) = diag {
        l.push(format!("DOC  {}", d.doc));
        l.push(format!("  triggers     : {}", if d.declares.is_empty() { "(none)".into() } else { d.declares.join(", ") }));
        l.push(format!("  VERDICT      : {}", if d.injects { "\u{2713} INJECTED" } else { "\u{2717} NOT INJECTED" }));
        l.push(format!("  REASON       : {}", d.motif));
        if let Some(detail) = &d.detail {
            let pretty = stringify(detail, Indent::Spaces(2)).unwrap_or_default();
            l.push(format!("  DETAIL       : {}", pretty.split('\n').collect::<Vec<_>>().join("\n                 ")));
        }
        if let Some(trap) = &d.trap {
            l.push(format!("  {trap}"));
        }
        l.push(String::new());
    }
    let r = &res.decision;
    let owner = |d: &JsStr| prop(&res.owners, d);
    let decl = |d: &JsStr| prop(&res.decls, d);
    l.push(format!("INJECTED \u{2014} {} doc(s)   [FRESH session simulated: a real session has already consumed its `once`]", r.inject.len()));
    for d in &r.inject {
        let src = owner(d);
        let shown = if ctxroute_jsops::truthy(&src) { text(&src) } else { "?".into() };
        l.push(format!("  \u{2713} {}   source={shown}   cadence={}", d.to_utf8_lossy(), text(&resolve_setting("mode", config, &decl(d), &src))));
    }
    if let Some((reading, awake)) = &r.meter {
        l.push(String::new());
        l.push(format!(
            "VOLUME \u{2014} this action {} c (session level judged on this action alone); doc(s) above their level: {}",
            text(&JsValue::Number(reading.gesture)),
            if awake.is_empty() { "none".into() } else { names(awake) }
        ));
    }
    // WARNING: THE TIERS ARE SAID ONLY WHEN A MATCHED DOC DECLARES THEM, and an unknown pressure is
    // NAMED: a doc shown with its calm cadence while a tier would replace it describes an engine
    // that does not exist.
    if !res.tiers.is_empty() {
        l.push(String::new());
        l.push(match &res.pressure {
            None => "PRESSURE \u{2014} unknown (this tool reads no state): every tier is inert here; simulate one with --pressure N%".into(),
            Some(p) => format!("PRESSURE \u{2014} simulated at {p} of the compaction window"),
        });
        for (d, tier) in &res.tiers {
            l.push(format!("  {}   tier={}", d.to_utf8_lossy(), if *tier == JsValue::Null { "none".into() } else { text(tier) }));
        }
    }
    let filtered = &r.filtered_out;
    if !filtered.is_empty() {
        l.push(String::new());
        l.push(format!("MATCHED BUT DISCARDED BY THE GLOBAL FILTER (filterMode/filterList, cascade defaults.{{source}} > global) \u{2014} {}", filtered.len()));
        l.extend(filtered.iter().map(|d| format!("  \u{1f6ab} {}", d.to_utf8_lossy())));
    }
    let response_of = |d: &JsStr| resolve_setting("response", config, &decl(d), &owner(d));
    let waiting: Vec<&JsStr> = res
        .matched
        .iter()
        .filter(|d| !r.inject.contains(d) && !filtered.contains(d) && (!matches!(response_of(d), JsValue::Null) || a.after.is_some()))
        .collect();
    if !waiting.is_empty() {
        l.push(String::new());
        l.push(if a.after.is_none() {
            format!("MATCHED BUT WAITING FOR THE TOOL'S ANSWER (`response`) \u{2014} decided AFTER the action, replay with --response \u{2014} {}", waiting.len())
        } else {
            format!("MATCHED BUT NOT FOR THIS ANSWER (decided before the action, or its `response` filter refused the answer) \u{2014} {}", waiting.len())
        });
        for d in &waiting {
            let filter = response_of(d);
            let tail = if matches!(filter, JsValue::Null) { "   (does not wait for an answer)".into() } else { format!("   response={}", json(&filter)) };
            l.push(format!("  \u{23f3} {}{tail}", d.to_utf8_lossy()));
        }
        if let Some(after) = &a.after {
            if let Some(cut) = response_values(after.field("response")).1 {
                l.push(format!("  \u{26a0}\u{fe0f} the answer was CUT ({cut} bound): a `scope` beyond it cannot see its text"));
            }
        }
    }
    let discarded: Vec<&JsStr> = res.matched.iter().filter(|d| !r.inject.contains(d) && !filtered.contains(d) && !waiting.contains(d)).collect();
    if !discarded.is_empty() {
        l.push(String::new());
        l.push(format!("MATCHED BUT DISCARDED BY THE CADENCE \u{2014} {}", discarded.len()));
        l.extend(discarded.iter().map(|d| format!("  ~ {}", d.to_utf8_lossy())));
    }
    l.push(String::new());
    l.push(format!("DECISION: {}", r.decision));
    Ok(l.join("\n"))
}
