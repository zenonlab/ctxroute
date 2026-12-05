//! G18 model twin: an independent model may not share code with what it judges.
//!
//! WARNING: a model exists ONLY to contradict its engine, and a model that copies the engine's SHAPE
//! cannot (paid in Node on 2026-08-23: model and gate both rebuilt a memory entry and dropped the
//! same flag; the exhaustive differential stayed green on a production bug for weeks). Port of
//! Node's `model-twin-gate`, for the Rust workspace.
//!
//! The pairs are DERIVED: a MODEL is a crate named `*-spec`; the crates it JUDGES are those whose
//! `[dev-dependencies]` name it. Two refusals, no exemption:
//! 1. a model depends on the JavaScript value and its operators only, never on an engine crate
//!    (a judge reading the engine's data agrees with it by construction);
//! 2. a model shares no run of `MIN_RUN` code tokens (comments and literal bodies blanked) with
//!    the sources of a crate it judges.

use crate::lexer::scan;
use crate::report::Report;
use crate::workspace::CrateSrc;
use std::collections::HashSet;

/// The shortest shared run that counts as a copy (Node's value, measured there).
pub const MIN_RUN: usize = 12;
/// The only crates a model may depend on: the language the intention is written in.
const PRIMITIVES: [&str; 3] = ["ctxroute-jsops", "ctxroute-jstext", "ctxroute-jsvalue"];
/// Anti-vacuity: models that exist today; a derivation finding fewer is broken, not clean.
const MIN_MODELS: usize = 1;

/// The crate names one manifest section declares (`[dependencies]`, `[dev-dependencies]`).
pub fn section_deps(manifest: &str, section: &str) -> Vec<String> {
    let mut inside = false;
    let mut out = Vec::new();
    for line in manifest.lines() {
        let code = line.split('#').next().unwrap_or("").trim();
        if code.starts_with('[') {
            inside = code == format!("[{section}]");
        } else if inside && let Some((name, _)) = code.split_once('=') {
            out.push(name.trim().to_string());
        }
    }
    out
}

/// Code tokens of one Rust source: identifiers and numbers, two-character operators, single
/// punctuation. Comments and literal bodies are blanked first, so prose never counts; `use`
/// declarations are dropped (an import declares a dependency, policed by the first refusal, and
/// copies no shape).
pub fn tokens(src: &str) -> Vec<String> {
    const PAIRS: [&str; 10] = ["::", "->", "=>", "==", "!=", "<=", ">=", "&&", "||", ".."];
    let code: Vec<char> = scan(src).code.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < code.len() {
        let c = code[i];
        if c.is_whitespace() {
            i += 1;
        } else if c.is_alphanumeric() || c == '_' {
            let start = i;
            while i < code.len() && (code[i].is_alphanumeric() || code[i] == '_') {
                i += 1;
            }
            let word: String = code[start..i].iter().collect();
            if word == "use" {
                // `use` is reserved: it only ever opens an import, which ends at its `;`.
                while i < code.len() && code[i] != ';' {
                    i += 1;
                }
                i += 1;
                continue;
            }
            out.push(word);
        } else {
            let two: String = code[i..(i + 2).min(code.len())].iter().collect();
            let wide = PAIRS.contains(&two.as_str());
            out.push(if wide { two } else { c.to_string() });
            i += if wide { 2 } else { 1 };
        }
    }
    out
}

/// The first run of `len` tokens of `model` that also occurs in `judged`, as text.
pub fn shared_run(model: &[String], judged: &[String], len: usize) -> Option<String> {
    if len == 0 || model.len() < len || judged.len() < len {
        return None;
    }
    let windows: HashSet<&[String]> = judged.windows(len).collect();
    model.windows(len).find(|w| windows.contains(w)).map(|w| w.join(" "))
}

/// The length of the longest run shared by both (a run of k shared implies one of k - 1, so the
/// length is found by bisection: O(N log N)).
pub fn longest_shared(model: &[String], judged: &[String]) -> usize {
    let (mut found, mut beyond) = (0, model.len().min(judged.len()) + 1);
    while found + 1 < beyond {
        let mid = (found + beyond) / 2;
        if shared_run(model, judged, mid).is_some() { found = mid } else { beyond = mid }
    }
    found
}

fn src_tokens(c: &CrateSrc) -> Vec<(String, Vec<String>)> {
    c.files.iter().filter(|f| f.rel.contains("/src/")).map(|f| (f.rel.clone(), tokens(&f.text))).collect()
}

pub fn check(crates: &[CrateSrc]) -> Report {
    let mut r = Report::new("G18 model twin", "model/judged pair(s)");
    let mut longest = 0;
    let models: Vec<&CrateSrc> = crates.iter().filter(|c| c.name.ends_with("-spec")).collect();
    if models.len() < MIN_MODELS {
        r.violations.push(format!("{} model crate(s) found, at least {MIN_MODELS} exist: the derivation is broken", models.len()));
        return r;
    }
    for model in models {
        for dep in section_deps(&model.manifest, "dependencies") {
            if !PRIMITIVES.contains(&dep.as_str()) {
                r.violations.push(format!("model {} depends on {dep}: a model reads the JavaScript value only, never an engine crate", model.name));
            }
        }
        let own = src_tokens(model);
        let judged: Vec<&CrateSrc> = crates.iter().filter(|c| section_deps(&c.manifest, "dev-dependencies").contains(&model.name)).collect();
        if judged.is_empty() {
            r.violations.push(format!("model {} judges no crate: no crate names it in [dev-dependencies]", model.name));
        }
        // O(N): each judged file is indexed once, each model file's windows looked up once.
        for defendant in judged {
            r.examined += 1;
            for (judged_file, theirs) in src_tokens(defendant) {
                for (model_file, mine) in &own {
                    longest = longest.max(longest_shared(mine, &theirs));
                    if let Some(run) = shared_run(mine, &theirs, MIN_RUN) {
                        r.violations.push(format!("{model_file} shares {MIN_RUN} tokens with {judged_file}: `{run}` (rewrite it from the intention)"));
                    }
                }
            }
        }
    }
    r.note = Some(format!("longest shared run {longest} token(s), refused from {MIN_RUN}"));
    r
}
