//! The disk reads of `tools/lint-corpus.js`: every helper fails OPEN the way Node's does (an
//! absent or unreadable file is an empty state, never a crash), so the lint itself decides.

use std::path::Path;

use ctxroute_jsvalue::{JsObject, JsStr, JsValue, object};

/// `readJSON(p)`: the parsed file, or None when absent, unreadable or not JSON.
pub fn read_json(p: &str) -> Option<JsValue> {
    let bytes = std::fs::read(p).ok()?;
    ctxroute_jsvalue::parse(&JsStr::from(String::from_utf8_lossy(&bytes).as_ref())).ok()
}

/// `readFileSync(p, 'utf8')`, None where Node throws.
pub fn read_text(p: &str) -> Option<String> {
    std::fs::read(p).ok().map(|b| String::from_utf8_lossy(&b).into_owned())
}

/// `listMdFiles(root)`: every `.md` beneath `root`, relative, `/`-separated, in walk order; an
/// unreadable folder is skipped.
pub fn list_md_files(root: &Path) -> Vec<String> {
    let mut out = Vec::new();
    walk(root, root, &mut out);
    out
}

fn walk(root: &Path, dir: &Path, out: &mut Vec<String>) {
    let Ok(entries) = ctxroute_sys::dir::read_dir(dir) else { return };
    for e in entries.flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        let f = dir.join(&name);
        if e.file_type().is_ok_and(|t| t.is_dir()) {
            walk(root, &f, out);
        } else if name.ends_with(".md") {
            let rel = f.strip_prefix(root).unwrap_or(&f);
            let parts: Vec<String> = rel.components().map(|c| c.as_os_str().to_string_lossy().into_owned()).collect();
            out.push(parts.join("/"));
        }
    }
}

/// `/^[\w.-]+$/`: ASCII word characters, dots and hyphens, at least one.
fn bare(term: &JsStr) -> bool {
    let t = term.to_utf8_lossy();
    // A lone surrogate decodes to U+FFFD, which is not in the class: refused as JS refuses it.
    !t.is_empty() && t.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'.' || b == b'-')
}

/// `bareTerms(entry)`: the entry's bare match words and rule patterns, lowercased.
fn bare_terms(entry: &JsValue) -> Vec<String> {
    if !matches!(entry, JsValue::Object(_) | JsValue::Array(_)) {
        return Vec::new();
    }
    let mut terms: Vec<JsValue> = match entry.field("match") {
        JsValue::String(s) => vec![JsValue::String(s.clone())],
        JsValue::Array(a) => a.clone(),
        _ => Vec::new(),
    };
    if let JsValue::Array(rules) = entry.field("rules") {
        terms.extend(rules.iter().map(|r| if ctxroute_jsops::truthy(r) { r.field("pattern").clone() } else { r.clone() }));
    }
    terms.iter().filter_map(|t| t.as_str().filter(|s| bare(s)).map(|s| s.to_utf8_lossy().to_ascii_lowercase())).collect()
}

/// `projectRoots(config)`: the skills' bare terms, deduplicated in first-seen order.
pub fn project_roots(config: &JsValue) -> Vec<JsValue> {
    let mut seen: Vec<String> = Vec::new();
    // `Object.values(config.skills || {})`: an object's values, an array's elements.
    let entries: Vec<&JsValue> = match config.field("skills") {
        JsValue::Object(skills) => skills.iter().map(|(_, e)| e).collect(),
        JsValue::Array(a) => a.iter().collect(),
        _ => Vec::new(),
    };
    // A Set beside the ordered list: first-seen order kept, each membership test O(1).
    let mut known: std::collections::HashSet<String> = std::collections::HashSet::new();
    for t in entries.into_iter().flat_map(bare_terms) {
        if known.insert(t.clone()) {
            seen.push(t);
        }
    }
    seen.iter().map(|t| JsValue::from(t.as_str())).collect()
}

/// `hasSourceTag(file)`: one line, trimmed, reads `[source: <...>.md]` or `[source: ...skill/...]`
/// (`/^\[source:\s*[^\]]+(\.md|skill\/[^\]]*)\]$/`).
pub fn has_source_tag(file: &str) -> bool {
    let Some(text) = read_text(file) else { return false };
    text.split('\n').any(|l| {
        let t = JsStr::from(l).trim().to_utf8_lossy();
        let Some(inner) = t.strip_prefix("[source:").and_then(|r| r.strip_suffix(']')) else { return false };
        if inner.contains(']') {
            return false;
        }
        (inner.len() > 3 && inner.ends_with(".md")) || inner.match_indices("skill/").any(|(i, _)| i >= 1)
    })
}

/// `mcpServers(home)`: the server names of the three harness files, first-seen order.
pub fn mcp_servers(home: &Path) -> Vec<JsValue> {
    let mut names: Vec<JsStr> = Vec::new();
    // A Set beside the ordered list (Node's `new Set`): exact UTF-16 keys, O(1) membership.
    let mut known: std::collections::HashSet<JsStr> = std::collections::HashSet::new();
    for f in [home.join(".claude.json"), home.join(".mcp.json"), home.join(".claude").join("settings.json")] {
        if let Some(JsValue::Object(servers)) = read_json(&f.to_string_lossy()).map(|j| j.field("mcpServers").clone()) {
            for (k, _) in servers.iter() {
                if known.insert(k.clone()) {
                    names.push(k.clone());
                }
            }
        }
    }
    names.into_iter().map(JsValue::String).collect()
}

/// `declarationOf(file, rel, rulesPerDoc)`: the frontmatter, or the declaration its rules imply.
pub fn declaration_of(file: &str, rules: Option<&Vec<JsValue>>) -> JsValue {
    let Some(text) = read_text(file) else { return JsValue::Object(JsObject::new()) };
    let fm = ctxroute_frontmatter::parse(&JsValue::from(text.as_str()));
    if fm.has_frontmatter {
        return JsValue::Object(fm.data);
    }
    let Some(rules) = rules.filter(|r| !r.is_empty()) else { return JsValue::Object(JsObject::new()) };
    let patterns: Vec<JsValue> = rules.iter().map(|r| r.field("pattern").clone()).filter(|p| p.as_str().is_some()).collect();
    let matched = if patterns.len() == 1 { patterns[0].clone() } else { JsValue::Array(patterns) };
    let mut decl = vec![("match", matched)];
    let first = &rules[0];
    for key in ["scope", "exclude"] {
        if let JsValue::Array(a) = first.field(key) {
            if !a.is_empty() {
                decl.push((key, JsValue::Array(a.clone())));
            }
        }
    }
    object(decl)
}
