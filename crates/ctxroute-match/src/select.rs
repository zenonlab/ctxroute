//! `matchingDocs`: the docs whose rules a gesture satisfies, first-rule order, each doc once.
//! Split in two so the work follows what it depends on: a `RuleSet` is compiled ONCE per corpus
//! (normalised pattern, doc id, the `keys` narrowing resolved), the candidates ONCE per gesture
//! (paths, commands, derived observables, normalised); a rule only asks "does my pattern bite".
//! WARNING: measured on the real corpus (4,115 docs, 14,986 rules), re-normalising every rule
//! per gesture cost ~100 ms per gesture in a debug build. The verdicts are the Node engine's,
//! case for case (exhaustive spec-differential): a narrowed rule reads its own universe, built once per gesture for every rule sharing its keys.

use crate::{norm_text, should_skip};
use crate::automaton::Automaton;
use crate::keys::trigger_keys;
use crate::values::{MAX_DEPTH, extract_file_paths, key_values, profile_words};
use ctxroute_jsops::{prop, truthy};
use ctxroute_jsvalue::{JsStr, JsValue};
use ctxroute_profile::{DEFAULT_PROFILE, DERIVED_OBSERVABLES};

/// The narrowing a rule's `keys` puts on the trigger, resolved at compile time.
struct Narrowed {
    /// Index in `RuleSet::universes` of the (path keys, command keys) the rule reads.
    universe: usize,
    /// Per derived observable: does the rule still read it?
    derived: Vec<bool>,
}

struct Compiled {
    rule: JsValue,
    pattern: JsStr,
    /// Index of `pattern` among the set's distinct non-empty patterns; None for the empty one.
    pid: Option<usize>,
    doc: Option<JsStr>,
    narrowed: Option<Narrowed>,
}

/// A rule list compiled for repeated matching.
pub struct RuleSet {
    rules: Vec<Compiled>,
    patterns: Vec<JsStr>,
    /// Built on the first `select`, kept with the set (the daemon keeps the set per corpus).
    automaton: std::sync::OnceLock<Automaton>,
    /// The distinct (path keys, command keys) of the narrowed rules: the real corpus has 7,326
    /// narrowed rules over a handful of key sets, so each set is extracted ONCE per gesture.
    universes: Vec<(Vec<JsStr>, Vec<JsStr>)>,
}

/// One rule compiled on its own (`compile_rule`), before the set interns its pattern and keys.
pub struct CompiledRule {
    rule: JsValue,
    pattern: JsStr,
    doc: Option<JsStr>,
    /// (path keys, command keys, derived observables read) when the rule carries `keys`.
    keys: Option<(Vec<JsStr>, Vec<JsStr>, Vec<bool>)>,
}

static PROFILE_KEYS: std::sync::LazyLock<(Vec<JsStr>, Vec<JsStr>)> = std::sync::LazyLock::new(|| (profile_words(DEFAULT_PROFILE.path_keys), profile_words(DEFAULT_PROFILE.command_keys)));

/// One rule of `RuleSet::compile`'s list: None for a falsy rule or one without a string
/// `pattern`, which the engine skips. Depends on the rule alone, so a caller may compile a list
/// in parallel and hand the results, IN LIST ORDER, to `RuleSet::from_compiled`.
pub fn compile_rule(rule: &JsValue) -> Option<CompiledRule> {
    if !truthy(rule) {
        return None;
    }
    let (path_keys, command_keys) = &*PROFILE_KEYS;
    let pattern = prop(rule, &"pattern".into()).as_str().map(norm_text)?;
    let keys = prop(rule, &"keys".into());
    let keys = truthy(&keys).then(|| {
        (
            trigger_keys(&keys, path_keys),
            trigger_keys(&keys, command_keys),
            DERIVED_OBSERVABLES.iter().map(|o| trigger_keys(&keys, &[JsStr::from(o.name)]).contains(&JsStr::from(o.name))).collect(),
        )
    });
    let doc = prop(rule, &"doc".into()).as_str().cloned();
    Some(CompiledRule { rule: rule.clone(), pattern, doc, keys })
}

impl RuleSet {
    /// Compile `rules` (a non-array compiles to no rule; a falsy rule or one without a string
    /// `pattern` is skipped, as the engine skips it).
    pub fn compile(rules: &JsValue) -> Self {
        Self::from_compiled(rules.items().iter().filter_map(compile_rule).collect())
    }

    /// The set of `compile_rule`'s results, in list order.
    pub fn from_compiled(list: Vec<CompiledRule>) -> Self {
        let mut universes: Vec<(Vec<JsStr>, Vec<JsStr>)> = Vec::new();
        let mut known: std::collections::HashMap<(Vec<JsStr>, Vec<JsStr>), usize> = std::collections::HashMap::new();
        let mut ids: std::collections::HashMap<JsStr, usize> = std::collections::HashMap::new();
        let mut patterns = Vec::new();
        let rules = list
            .into_iter()
            .map(|c| {
                let narrowed = c.keys.map(|(pk, ck, derived)| {
                    let u = (pk, ck);
                    let universe = *known.entry(u.clone()).or_insert_with(|| {
                        universes.push(u);
                        universes.len() - 1
                    });
                    Narrowed { universe, derived }
                });
                let pid = (!c.pattern.is_empty()).then(|| {
                    *ids.entry(c.pattern.clone()).or_insert_with(|| {
                        patterns.push(c.pattern.clone());
                        patterns.len() - 1
                    })
                });
                Compiled { rule: c.rule, pattern: c.pattern, pid, doc: c.doc, narrowed }
            })
            .collect();
        Self { rules, patterns, automaton: std::sync::OnceLock::new(), universes }
    }

    /// Which patterns occur in at least one normalised candidate of `list`.
    fn found(&self, list: &[(JsStr, JsStr)]) -> Vec<bool> {
        let auto = self.automaton.get_or_init(|| Automaton::build(&self.patterns.iter().map(JsStr::units).collect::<Vec<_>>()));
        let mut found = vec![false; self.patterns.len()];
        for (low, _) in list {
            auto.scan(low.units(), &mut found);
        }
        found
    }

    /// The docs this gesture selects.
    pub fn select(&self, payload: &JsValue) -> Vec<JsStr> {
        let field = |k: &str| if truthy(payload) { prop(payload, &k.into()) } else { payload.clone() };
        let tool = Some(field("toolName")).filter(truthy).unwrap_or(JsValue::from(""));
        let input = Some(field("toolInput")).filter(truthy).unwrap_or(JsValue::Object(Default::default()));
        let commands = key_values(&input, &profile_words(DEFAULT_PROFILE.command_keys), MAX_DEPTH);
        if commands.iter().any(is_git) {
            return Vec::new();
        }
        let with_norm = |list: Vec<JsStr>| -> Vec<(JsStr, JsStr)> { list.into_iter().map(|c| (norm_text(&c), c)).collect() };
        let paths = extract_file_paths(&tool, &input, &profile_words(DEFAULT_PROFILE.path_keys));
        let base = with_norm(paths.into_iter().chain(commands.iter().cloned()).collect());
        let derived: Vec<Vec<(JsStr, JsStr)>> = DERIVED_OBSERVABLES.iter().map(|obs| with_norm(commands.iter().flat_map(|c| (obs.derive)(c)).collect())).collect();
        let mut matched: Vec<JsStr> = Vec::new();
        // Every pattern present in `base` and in each derived list, found in one pass per text.
        let (in_base, in_derived) = (self.found(&base), derived.iter().map(|d| self.found(d)).collect::<Vec<_>>());
        // Each narrowed universe (its own paths and commands), built once for every rule reading it.
        let own: Vec<(Vec<(JsStr, JsStr)>, Vec<bool>)> = self
            .universes
            .iter()
            .map(|(pk, ck)| {
                let list = with_norm(extract_file_paths(&tool, &input, pk).into_iter().chain(key_values(&input, ck, MAX_DEPTH)).collect());
                let found = self.found(&list);
                (list, found)
            })
            .collect();
        for c in &self.rules {
            // A rule's pattern is looked up in what it reads (its universe, then each derived list
            // it keeps): absent from all of them it cannot bite, and is skipped before anything is
            // built (the real corpus holds 12,728 rules, nearly all of them silent on a given
            // action). The empty pattern is in every candidate, so it hits any non-empty list.
            let hit = |list: &[(JsStr, JsStr)], found: &[bool]| c.pid.map_or(!list.is_empty(), |p| found[p]);
            let (first, first_found) = match &c.narrowed {
                None => (&base, &in_base),
                Some(n) => (&own[n.universe].0, &own[n.universe].1),
            };
            let reads = |i: usize| c.narrowed.as_ref().is_none_or(|n| n.derived[i]);
            if !hit(first, first_found) && !derived.iter().zip(&in_derived).enumerate().any(|(i, (d, f))| reads(i) && hit(d, f)) {
                continue;
            }
            let bites = |list: &[(JsStr, JsStr)]| list.iter().filter(|(low, _)| low.includes(&c.pattern)).map(|(_, raw)| raw.clone()).collect::<Vec<_>>();
            let mut biting = bites(first);
            for (i, candidates) in derived.iter().enumerate() {
                if reads(i) {
                    biting.extend(bites(candidates));
                }
            }
            if biting.is_empty() {
                continue;
            }
            if let Some(doc) = &c.doc
                && !matched.contains(doc)
                && !should_skip(&c.rule, &biting, &input)
            {
                matched.push(doc.clone());
            }
        }
        matched
    }
}

fn is_git(command: &JsStr) -> bool {
    let t = command.trim_start();
    let u = t.units();
    let head: Vec<u16> = "git".encode_utf16().collect();
    u.starts_with(&head) && u.get(3).is_some_and(|&c| ctxroute_jstext::is_js_whitespace(c))
}

/// One-shot form: compile `rules`, select for `payload`. A non-array `rules` selects nothing
/// (after the `git` check, as the engine orders them: both answer empty).
pub fn matching_docs(rules: &JsValue, payload: &JsValue) -> Vec<JsStr> {
    RuleSet::compile(rules).select(payload)
}
