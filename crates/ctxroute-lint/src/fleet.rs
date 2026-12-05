//! The fleet audit (port of `src/lint.js`): invalid declarations (DELEGATED to the frontmatter
//! validator, never re-judged here), ghost rules, hard-coded source tags, patterns anchored on a
//! project folder (silent in any other copy of that project), MCP servers without a doc; then
//! the level filter and whether the run must scream.

use ctxroute_jsops::{includes, same_value_zero, truthy};
use ctxroute_jsvalue::{JsObject, JsStr, JsValue, object};

pub const LEVELS: [&str; 3] = ["error", "warn", "info"];
pub const DEFAULT_LEVEL: &str = "warn";

fn finding(level: &str, code: &str, target: &JsValue, message: &str) -> JsValue {
    object(vec![("level", JsValue::from(level)), ("code", JsValue::from(code)), ("target", target.clone()), ("message", JsValue::from(message))])
}

fn list(x: &JsValue) -> &[JsValue] {
    x.items()
}

/// The first non-final path segment of `pattern` that is a known project root.
fn crossed_root(pattern: &JsStr, known: &[JsStr]) -> Option<JsStr> {
    let lower = pattern.to_lower_case();
    let slashed = JsStr::join(&lower.split(&"\\".into()), &"/".into());
    let segments = slashed.split(&"/".into());
    segments[..segments.len().saturating_sub(1)].iter().find(|s| known.contains(s)).cloned()
}

/// `[{ pattern, root }]` for every match or rule pattern that crosses a project root folder.
pub fn anchored_patterns(declaration: &JsValue, roots: &JsValue) -> Vec<(JsStr, JsStr)> {
    let known: Vec<JsStr> = list(roots).iter().filter_map(JsValue::as_str).map(JsStr::to_lower_case).collect();
    let empty = object(vec![]);
    let d = if truthy(declaration) { declaration } else { &empty };
    let mut patterns: Vec<JsValue> = match d.field("match") {
        JsValue::String(t) => vec![JsValue::String(t.clone())],
        other => list(other).to_vec(),
    };
    patterns.extend(list(d.field("rules")).iter().map(|r| if truthy(r) { r.field("pattern").clone() } else { r.clone() }));
    patterns.iter().filter_map(JsValue::as_str).filter_map(|p| crossed_root(p, &known).map(|root| (p.clone(), root))).collect()
}

fn anchored_findings(d: &JsValue, roots: &JsValue) -> Vec<JsValue> {
    anchored_patterns(d.field("declaration"), roots)
        .into_iter()
        .map(|(p, root)| {
            let (p, r) = (p.to_utf8_lossy(), root.to_utf8_lossy());
            finding(
                "error",
                "project-anchored-pattern",
                d.field("filePath"),
                &format!("pattern \"{p}\" contains the project folder \"{r}/\": silent in any copy of that project (a worktree has another folder name). Put the in-project part in the pattern and \"{r}\" in scope."),
            )
        })
        .collect()
}

fn docs(state: &JsValue) -> Vec<&JsValue> {
    list(state.field("docs")).iter().filter(|d| truthy(d) && d.field("filePath").as_str().is_some()).collect()
}

/// Every finding, in Node's order.
pub fn analyze(state: &JsValue) -> Vec<JsValue> {
    let empty = object(vec![]);
    let e = if truthy(state) { state } else { &empty };
    let mut out = Vec::new();
    for d in docs(e) {
        let declaration = match d.field("declaration") {
            JsValue::Object(o) => o.clone(),
            _ => JsObject::new(),
        };
        for err in ctxroute_frontmatter::validate(&declaration) {
            out.push(finding("error", "invalid-declaration", d.field("filePath"), &err));
        }
    }
    for file in list(e.field("ghostDocs")) {
        out.push(finding("error", "ghost-rule", file, "a rule targets this .md, it does not exist: rule dead in silence."));
    }
    for d in docs(e).into_iter().filter(|d| truthy(d.field("tagSourceEnDur"))) {
        out.push(finding(
            "error",
            "hardcoded-source-tag",
            d.field("filePath"),
            "a [source: \u{2026}] tag is written INSIDE this doc: the engine already adds it, and the canary counts it as an injection that arrived.",
        ));
    }
    for d in docs(e) {
        out.extend(anchored_findings(d, e.field("projectRoots")));
    }
    let covered: Vec<JsValue> = list(e.field("documentedServers")).iter().chain(list(e.field("declaredServers"))).cloned().collect();
    for server in list(e.field("mcpServers")) {
        if covered.iter().any(|c| same_value_zero(c, server)) {
            continue;
        }
        let name = ctxroute_jsops::to_js_string(server).to_utf8_lossy();
        out.push(finding("warn", "mcp-without-doc", server, &format!("MCP server wired without a doc. Write docs/mcp/{name}.md, or put it in filterList if it is deliberate.")));
    }
    out
}

fn level_index(level: &JsValue) -> i64 {
    LEVELS.iter().position(|l| level.as_str().is_some_and(|t| *t == JsStr::from(*l))).map_or(-1, |i| i as i64)
}

/// The findings at or above `level` (`off` = none; an unknown level reads as the default). A
/// finding of an unknown level always passes, as `indexOf` = -1 does in Node.
pub fn apply_filter(findings: &JsValue, level: &JsValue) -> Vec<JsValue> {
    if level.as_str().is_some_and(|t| *t == JsStr::from("off")) {
        return Vec::new();
    }
    let threshold = if includes(&LEVELS.map(JsValue::from), level) { level_index(level) } else { level_index(&JsValue::from(DEFAULT_LEVEL)) };
    list(findings).iter().filter(|c| truthy(c) && level_index(c.field("level")) <= threshold).cloned().collect()
}

pub fn should_scream(findings: &JsValue) -> bool {
    list(findings).iter().any(|c| truthy(c) && c.field("level").as_str().is_some_and(|t| *t == JsStr::from("error")))
}
