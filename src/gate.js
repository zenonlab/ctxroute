// ═══════════════════════════════════════════════════════════════════════
// GATE (unified gate) — PURE. What should be done with this tool call?
// ═══════════════════════════════════════════════════════════════════════
//
// ⚠️ ZERO I/O (gate `gate-must-stay-pure`). The caller (doc-inject.js) reads
//    corpus/config/state and applies the decision; this module only DECIDES.
//    Mutated by Stryker (mutate + include Stryker, cf quality-configs.md).
//
// ⚠️ THIS IS THE PIECE THAT REPLACES the injection of protect-files.js AT THE SWITCHOVER.
//    Behavioural parity REQUIRED on the migrated corpus (everything in dumb mode):
//    same docs, same instants.
//    Sealed by pretool-differential.test.js (spawn old vs new engine).
//
// ⚠️ The per-DOC dedup (smart/once modes, "foreign tools" counters) is
//    the whole reason for the merge — but it only ACTIVATES when a doc moves
//    out of `dumb`, a human job after the switchover (decision 8 of the plan).
// ═══════════════════════════════════════════════════════════════════════

'use strict';

const { shouldInjectFor, targetExcluded } = require('./lib-pure');
const { settingRegistry, takeSetting, LOCK } = require('./frontmatter');
const { responseRefuses } = require('./response-pure');
const costPure = require('./cost-pure');
const categoryPure = require('./category-pure');

// ⚠️ `confirm`/`ask` REMOVED on 05/08/2026 (together with `WRITE_TOOLS`, which only
//    existed for it). NEVER reintroduce it: ① `ask` escalates to the HUMAN, the
//    exact opposite of the 0-human that founds this framework; ② Codex does not
//    support it (silent degradation ⇒ one same word, two meanings depending on the harness);
//    ③ `enforce` already covers "stop a gesture", automatically and
//    identically on both harnesses — two words for one need = anti-synonym law.
//    It had been at `false` in the config since the switchover: dead, and nobody saw it.

// ═══════════════════════════════════════════════════════════════════════
// CASCADE OF AUTHORITIES — 4 LEVELS, A SINGLE POINT (here). 04/08/2026.
// ═══════════════════════════════════════════════════════════════════════
//   ① entry (frontmatter of the doc / entry of the skill registry) = last word
//   ② defaults.{source}  (JSON) — "every doc of THIS category"
//   ③ global mode/defaultThreshold/defaultDriftUnit (JSON) — the whole corpus
//   ④ FRAMEWORK default, hard-coded (exists even without any JSON)
//
// ⚠️ Level ② generalises the old `skillDefaults`, which only opened that level
//    to skills. Two words for one same level = anti-synonym law violated:
//    `skillDefaults` is DELETED, never kept as an alias (two truths drift).
//
// ⚠️ NEVER copy this cascade elsewhere (neither into a source, nor into a
//    shell): a source POSES the entry, it resolves NOTHING. It is the rule
//    that already existed for driftUnit — extended to mode and threshold.
//
// ⚠️ DELIBERATE ASYMMETRY, measured, NOT to be "fixed": the `skill` source
//    SKIPS level ③ and its framework default is `once` (the docs: `smart`).
//    A skill is project knowledge — loading it once is enough; a doc is
//    a reminder of a gesture. Uniformising them would flip ALL the skills at
//    the first global config posted = silent regression (contract §6).
// ✅ 23/09/2026: that asymmetry is now DATA in `frontmatter.settingRegistry()` (`mode`:
//    `global(source)` answers null for `skill`, `framework: { skill: 'once', '': 'smart' }`), read by the ONE
//    cascade below — `FRAMEWORK_DEFAULTS` held it for `mode` alone, beside four other
//    resolvers that each re-wrote the same four stages by hand.

// Level ②: the defaults declared for THIS source. Absent = empty object (total
// fallback — an undeclared category behaves exactly as before).
function defaultsOf(config, source) {
  const d = config && config.defaults;
  const v = d && source ? d[source] : null;
  return v || {};
}

// ═══════════════════════════════════════════════════════════════════════
// THE ONE CASCADE (23/09/2026) — every setting resolves HERE, through the same four stages
// ═══════════════════════════════════════════════════════════════════════
// ⚠️ entry > `defaults.{source}` > global (unless the setting has none, or skips it for
//    this source) > framework default. A stage is accepted only if its value is VALID for
//    that setting (`takeSetting`), otherwise the cascade GOES DOWN — the TOTAL fallback.
// 🔴 WHY ONE FUNCTION: there were five resolvers, one per setting, each re-writing the four
//    stages by hand. They had already diverged once — `threshold` checked validity at
//    stage ② only, so `0` crossed stages ① and ③ (43 divergence classes, 19/08/2026) — and
//    `category` shipped with a stage accepted on the mere PRESENCE of its key (22/09/2026).
//    Both were ONE defect class: a stage rule written N times. It is written once now.
// 🛑 The per-setting knowledge (validity, global key, framework default) is DATA in
//    `frontmatter.settingRegistry()`; this function knows no setting by name.
function resolveSetting(name, config, decl, source) {
  const s = settingRegistry()[name];
  const fromEntry = decl ? takeSetting(name, decl[name]) : undefined;
  if (fromEntry !== undefined) return fromEntry;
  const fromCategory = takeSetting(name, defaultsOf(config, source)[name]);
  if (fromCategory !== undefined) return fromCategory;
  const globalKey = s.global ? s.global(source) : null;
  if (globalKey && config) {
    const fromGlobal = takeSetting(name, config[globalKey]);
    if (fromGlobal !== undefined) return fromGlobal;
  }
  return source in s.framework ? s.framework[source] : s.framework[''];
}

// Effective mode for ONE doc — full cascade above.
function modeForDoc(config, decl, source) {
  return resolveSetting('mode', config, decl, source);
}

// Effective threshold for ONE doc: decl.threshold (POSED by a source from the
// frontmatter, never resolved by it) > defaults.{source} > global
// defaultThreshold > 4.
// 🛑 THIS COMMENT LEGITIMISED A BUG FOR WEEKS (fixed 09/08/2026).
//    It said "posed by a SOURCE — e.g. MCP, resolved from
//    servers.{name}.threshold", describing a source that RESOLVES. That is
//    exactly what `sources/mcp.js` did: it ALWAYS posed a value,
//    so the cascade stopped at level ① and `defaults.mcp` was INERT.
//    A source POSES what the author declared; it NEVER has the right to
//    fill in a default — that is what lets the following levels exist.
// ⚠️ COMMENT FIXED ON 29/07/2026 — it asserted the OPPOSITE of reality and
//    cost a doubt in session ("will my doc be rejected?").
//    It said: "FILE docs have no threshold in their frontmatter
//    (unknown key = frontmatter rejected)". That was true BEFORE 17/07/2026;
//    since then, `threshold` is an ADMITTED key of the file frontmatter (validated by
//    frontmatter.js: integer ≥ 1) and therefore does reach here in `decl`.
//    VERIFIED live: `{mode:'smart', threshold:5}` → validate() = [] and
//    thresholdForDoc returns 5 (4 without the key).
//    ⚠️ `threshold` only has an effect IF `mode: smart` — in `dumb`/`once` the counter
//    is never consumed (cf below), so the threshold is DEAD IN SILENCE.
//    This inconsistency is not yet detected by ANY gate (tracked in EVAL-SESSIONS).
// ⚠️ 04/08/2026: level ② (defaults.{source}) inserted — SAME cascade as mode.
//    A threshold is valid at its level if it is an integer ≥ 1, otherwise we GO DOWN
//    (total fallback: an invalid value never crashes anything, it ignores itself).
// 🔴 THE VALIDITY RULE WAS DIFFERENT AT EACH STAGE — found 19/08/2026 by the cadence
//    differential, 43 divergence classes, all the same defect. Stage ② demanded `>= 1`;
//    stages ① and ③ accepted ANY integer, so `0` got through. And a `smart` doc with
//    threshold 0 evaluates `drift >= 0` ⇒ ALWAYS true ⇒ it becomes `dumb`: a SECOND WAY
//    to say what `dumb` already says, silently, for the whole fleet.
// ⚠️ THE UPSTREAM VALIDATORS ALL REFUSE 0 (frontmatter, skills schema, `defaultThreshold`
//    minimum:1) — AND THAT IS NOT A REASON. `config-gate` is a TEST, not a runtime guard:
//    nothing validates `ctxroute-config.json` when the hook reads it, so a hand-edited
//    `defaultThreshold: 0` reached here. Defense in depth: a threshold is a COUNT of
//    ticks, so it is an integer >= 1 at EVERY stage, and an invalid value IGNORES ITSELF
//    and lets the next stage exist (total fallback).
function thresholdForDoc(config, decl, source) {
  return resolveSetting('threshold', config, decl, source);
}

// Unit of the `smart` counter for ONE doc — CASCADE OF 3 AUTHORITIES (exact mirror of
// mode/threshold): decl (the entry: frontmatter/skill, posed by the source) >
// global `defaultDriftUnit` (JSON) > FRAMEWORK default 'tool' (exists even without
// any config). `tool` = historical behaviour IDENTICALLY (counter
// sinceLastCall) — the parity differentials see NOTHING change.
// `turn` = compares the session's turn counter (turn-count.js gate).
// ⚠️ Degenerate outside of smart: dumb/once never call this value.
function driftUnitForDoc(config, decl, source) {
  return resolveSetting('driftUnit', config, decl, source);
}

// ═══════════════════════════════════════════════════════════════════════
// GLOBAL FILTER BY TARGET (52, 15/08/2026) — "NEVER inject on these tools"
// ═══════════════════════════════════════════════════════════════════════
//
// ⚠️ GENERALISES `filterMode`/`filterList` from "MCP servers" to "TARGET"
//    (server OR exact tool name OR wildcard `*`) — SAME WORDS, zero vocabulary
//    created. The asymmetry was class ㊴: a global filter existed for the
//    servers and not for the tools, without justification.
// ⚠️ THE PAIR CASCADES TOGETHER: the level that provides `filterMode` ALSO provides
//    its list (list absent = empty). Mixing the list of one level with the mode
//    of another would be a rule no author ever wrote — ambiguity, the
//    real danger of these extensions (㊺①). `filterMode: "none"` DECLARED in
//    `defaults.{source}` OPTS the category OUT of a global filter (the mirror
//    of the explicit `enforce: false` — without it, the level would be un-opt-out-able).
// ⚠️ FAIL-OPEN: unknown value = no filter, never a guessed block.
// 🛑 A FILTER THAT CUTS IS A SILENCE: `decide` RETURNS the discarded docs
//    (`filteredOut`) so that the gate ANNOUNCES it and `explain.js` NAMES it —
//    without that we would ship a mute hole believing we shipped a setting.
const FILTER_MODES = ['none', 'whitelist', 'blacklist'];
function filterOf(config, source) {
  const cat = defaultsOf(config, source);
  if (FILTER_MODES.includes(cat.filterMode)) {
    return { mode: cat.filterMode, list: cat.filterList };
  }
  return { mode: config && config.filterMode, list: config && config.filterList };
}

// Is the gesture discarded for THE DOCS OF THIS SOURCE? (pure predicate shared
// with yesterday's MCP source — lib-pure.targetExcluded, single source of the matching).
function excludedTargetsFor(config, source, toolName) {
  const f = filterOf(config, source);
  return targetExcluded(f.mode, f.list, toolName);
}

// ═══════════════════════════════════════════════════════════════════════
// `enforce` (05/08/2026) — STOP the gesture, instead of merely informing it.
// ═══════════════════════════════════════════════════════════════════════
//
// ⚠️ WHY THIS WORD EXISTS — a fact from the official doc, measured on 04/08/2026:
//    the `additionalContext` of a PreToolUse arrives "next to the tool result",
//    therefore AFTER the execution. An injection CANNOT prevent the gesture
//    it targets, it protects the next one. The founding incident of the framework
//    (a real payment click) would NOT have been avoided by an injected doc.
//    Only a refusal does that. It is the only hole the cadence did not plug.
//
// ⚠️ IT REMAINS THE EXCEPTION, NEVER THE RULE: "the injection informs, never
//    blocks" remains the DEFAULT (absent ⇒ behaviour as before, byte for byte).
//    A convenience reminder that blocks makes the system unbearable, and a
//    system one endures ends up unplugged — we would lose ALL the rules.
//
// ⚠️ THIS IS NOT A SECURITY MEASURE, it is a GUARDRAIL. The gate is fail-open by
//    contract: hook dead ⇒ the tool passes. It protects against a distracted agent,
//    never against an adversary. Never present it otherwise.
//
// Cascade IDENTICAL to the other settings (entry > defaults.{source} > framework
// default `false`). ⚠️ NO GLOBAL level: a global `enforce` would block the
// first gesture of every session on every doc — the system one unplugs.
// An explicit `false` CANCELS the inheritance: without it, a category moved to
// enforce would be UN-OPT-OUT-ABLE (the classic dead end of cascades).
function enforceForDoc(config, decl, source) {
  return resolveSetting('enforce', config, decl, source);
}

// `enforce` FOLLOWS THE CADENCE — it has NO rhythm of its own (05/08/2026).
// The block happens when the doc injects: same condition, a single axis.
// That is what keeps the word tiny, and ALL the modes usable:
//   `once`  → one block, then nothing more for the session.
//   `smart` → one block, pass, then a new block after N calls.
//   `dumb`  → block / pass / block / pass… alternating.
//
// ⚠️ NO mode is forbidden, and that is NOT an oversight: the anti-loop
//    guarantee does not come from a filter on the mode but from the ALTERNATION
//    (`denied` flag, cf `decide`). A block is never followed by a
//    block — so the agent can ALWAYS redo its gesture on the next attempt.
//    Filtering `dumb` here would be redundant AND would cripple the language.
//
// 🛑 THERE IS ONLY ONE NAME FOR THIS PREDICATE — `enforceForDoc` (10/08/2026).
//    An alias `bloqueForDoc` existed here, `return enforceForDoc(...)`
//    identically: TWO exported names for ONE code path, that is to say the
//    anti-synonym law violated in the very file that embodies the language. No
//    mutant could catch it (a pass-through has nothing to mutate). NEVER
//    reintroduce it: "to block" is not one more semantics than
//    "enforce", it is the same fact said twice.

// ═══════════════════════════════════════════════════════════════════════
// `category` — NARROW an injection to sessions carrying a matching category.
// ═══════════════════════════════════════════════════════════════════════
//
// ⚠️ THIS IS NOT A TRIGGER: it never CREATES an injection (same family as
//    `enforce`/`filterMode` — a behavior key, not `match`/`rules`/`tool`).
//    A doc/skill/tool-entry declares `category: [...]`; the SESSION carries
//    its own declared categories (an external fact, supplied by the caller —
//    same contract as `turnCount`: gate.js NEVER reads a store itself, it
//    stays pure). Absent on EITHER side = no restriction, parity preserved:
//    before this key existed, `categoryList` always answered `[]`.
//
// ⚠️ CASCADE — 2 LEVELS, NO GLOBAL STAGE, SAME REASONING AS `enforce`:
//    entry > `defaults.{source}` > (no restriction). A GLOBAL `category`
//    would silently restrict the very first gesture of every session on
//    every doc of the fleet — the system one unplugs. An explicit EMPTY
//    list at the entry does not exist as a distinct value (categoryList of
//    an absent/invalid declaration IS `[]`), so there is no `enforce:false`
//    equivalent to "opt out": an entry that wants no restriction simply
//    omits the key, which is the language's normal default-inheritance shape
//    everywhere else it does NOT need one (mode/threshold/driftUnit do,
//    because their FRAMEWORK default is a real value, not "nothing").
function categoryForDoc(config, decl, source) {
  // 🔴 FIXED (2026-09-22, found by cadence-differential ①bis): this used to
  //    accept a stage on the mere PRESENCE of the key (`'category' in decl`),
  //    never on the VALIDITY of its value — so `{ category: undefined }` (or
  //    any other form `categoryList` cannot normalize) resolved to `[]` and
  //    STOPPED the cascade, exactly like a legitimate "explicit no
  //    restriction", instead of falling through to `defaults.{source}`.
  //    Every other cascaded setting here accepts a stage only if its value
  //    is VALID (cf `resolve`/`enforceForDoc`'s `typeof === 'boolean'` guard);
  //    `category`'s own validity is "normalizes to a NON-EMPTY list" — the
  //    schema forbids an author from ever writing a valid, deliberately empty
  //    `category: []` (minItems: 1), so an empty result is ALWAYS invalid
  //    input, never a decision to fall through on.
  //    ✅ 23/09/2026: that validity rule is now the registry's `take` for `category`, applied
  //    by the ONE cascade — the class (a stage accepted on presence) cannot recur per setting.
  return resolveSetting('category', config, decl, source);
}

// ⚠️ A doc that names NO category is UNRESTRICTED (the operator's own spec:
//    "no category = generalist doc") — that is what makes `sessionCategories`
//    optional everywhere and keeps every pre-existing doc byte-identical.
// ⚠️ A doc that DOES name categories, on a session that declared NONE, is
//    EXCLUDED (fail-closed on the RESTRICTION, never fail-open into showing a
//    scoped doc to an unscoped session — the exact inverse of `enforce`'s own
//    fail-open, and deliberately so: `enforce` protects against OUR hook
//    dying, this protects against a doc author's INTENT being ignored).
// ⚠️ THE CONTEXT'S FACTS (2026-10-07) are `{categories, measured}`, built in ONE place —
//    `category-pure.contextFacts` (what a policy declared PLUS the identity ctxroute derived).
//    Anything else (absent, the 22/09 bare list) carries nothing and measures nothing, which
//    is fail-closed for every restriction and leaves an uncategorized doc untouched.
// 🛑 THE MEANING IS `category-pure.admits`, never restated here: flat = OR, grouped = AND,
//    `-x` SUBTRACTS, a negative on an unmeasured fact excludes. A doc with no `category`
//    resolves to NO condition, and no condition always holds — no guard needed for it.
function categoryExcluded(config, decl, source, sessionCategories) {
  return !categoryPure.admits(categoryForDoc(config, decl, source), sessionCategories);
}

// `response` — the filter a doc sets on the tool's ANSWER, or `null` when it does not wait for
// one. Same cascade as every setting (entry > `defaults.{source}` > framework `null`, no global
// stage — a global value would move every doc of the fleet after the action).
function responseForDoc(config, decl, source) {
  return resolveSetting('response', config, decl, source);
}

// `cost` — the volume level a doc watches, or `null` when it watches none. Same cascade as
// `response`: entry > `defaults.{source}` > framework `null`, no global stage.
function costForDoc(config, decl, source) {
  return resolveSetting('cost', config, decl, source);
}

// `gap` — the distance in volume a RE-delivery also waits for, or `null`. Full cascade like
// `threshold`: entry > `defaults.{source}` > global `defaultGap` > framework `null`.
function gapForDoc(config, decl, source) {
  return resolveSetting('gap', config, decl, source);
}

// `tiers` — the doc's rhythm under pressure, or `null`. Full cascade like `gap` (global `defaultTiers`).
function tiersForDoc(config, decl, source) {
  return resolveSetting('tiers', config, decl, source);
}

// The rhythm settings a tier may replace, each with its base resolver (`decideOver.rhythm`).
// ⚠️ Same list as `frontmatter.TIER_SETTINGS()` — `cadence-differential` ⑨ judges the behaviour.
const RHYTHM = { mode: modeForDoc, threshold: thresholdForDoc, driftUnit: driftUnitForDoc, gap: gapForDoc, enforce: enforceForDoc };

// Does this doc belong to the OTHER moment of the action? Before the answer, the docs that
// wait for it; after the answer, the docs that do not. `after` is `undefined` BEFORE.
// ⚠️ `!== null` and NOT a truthiness test: the resolved filter is an object or `null`, so the
//    two readings agree today — but a cascade that one day resolves to another falsy value
//    must not silently move a doc to the wrong moment. Stated by what the framework poses.
function otherMoment(config, decl, source, after) {
  return (responseForDoc(config, decl, source) !== null) !== (after !== undefined);
}

/**
 * THE gate's decision. PURE — mutates NO argument.
 *
 * @param {object} config  - ctxroute-config.json (mode, defaultThreshold, defaults…)
 * @param {object} decls   - { [doc]: frontmatter } of the WHOLE corpus (modes of the
 *                           "foreign" docs needed by the smart counters).
 * @param {string[]} matched - docs matched by the source, ORDER = injection order.
 * @param {object} state   - { [doc]: { seen, sinceLastCall, turn? } } BEFORE this call.
 * @param {number} [turnCount] - counter of the session's TURNS (turn-count.js
 *                           gate, UserPromptSubmit). CONTRACT: the caller
 *                           passes an integer (0 if unknown/unreadable) — never a
 *                           guard here (equivalent mutant). Consumed ONLY
 *                           by smart docs with driftUnit 'turn'.
 * @param {Object<string,string>} [owners] - OWNER source of each doc
 *                           (acc.owner, posed by the adapter) — the only entry of
 *                           level ② of the cascade (`defaults.{source}`).
 * @param {string} [toolName] - the TARGET of the gesture (global filter 52). ABSENT =
 *                           no filter by tool name can bite —
 *                           behaviour identical to BEFORE (parity).
 * @param {{categories?: string[], measured?: string[]}} [sessionCategories] - WHO is acting:
 *                           the context's facts as `category-pure.contextFacts` builds
 *                           them (declared names + derived identity + measured spaces;
 *                           an external fact, never read here). ABSENT = nothing carried:
 *                           only docs that themselves declare `category` can be affected
 *                           (parity for every other doc).
 * @param {{response: *}} [after] - the tool's ANSWER, handed over by the shell AFTER the
 *                           action ran (2026-09-23). ABSENT = the call BEFORE the action,
 *                           behaviour identical to before `response` existed (parity) except
 *                           that a doc waiting for an answer is left for later.
 * @param {{session: number, window?: (number|null)}} [volume] - what the context received before
 *                           this action and its compaction window (2026-12-03), read by `gap`.
 *                           ABSENT = nothing counts the volume: no distance is ever waited for.
 * ⚠️ `injectLockless`/`decisionLockless` = what a caller that CANNOT WRITE may deliver
 *    (2026-08-20). A JSDoc here is a VERIFIED CONTRACT — `tsc` refused the two new fields
 *    until this line declared them, and it was right to.
 * @returns {{ decision: 'none'|'allow'|'deny', inject: string[], injectLockless: string[], decisionLockless: 'none'|'allow'|'deny', state: object, changed: boolean, filteredOut: string[], categoryOut: string[], crossed: {doc: string, share: (string|null)}[] }}
 *
 * ⚠️ `changed` = the state REALLY moved — a 100% dumb corpus NEVER
 *    produces a write (perf parity with protect-files, which has no state).
 */
function decideOver(config, decls, matched, state, turnCount, owners, toolName, sessionCategories, after, volume) {
  const prev = state || {};
  // ⚠️ OWNER source of each doc (acc.owner, posed by the adapter) —
  //    the only entry of level ② of the cascade. ABSENT = cascade as BEFORE,
  //    identically (parity: the differentials see nothing change).
  const src = (doc) => (owners ? owners[doc] : undefined);
  // ── `tiers` (2026-12-03, § O): THE RHYTHM UNDER PRESSURE ──
  //    `pressure` = the share of the window the context holds BEFORE this action; the tier it
  //    reached replaces the rhythm settings it declares, for EVERY reading below (delivery, drift
  //    of the docs this action ignores, refusal, the lock-less subset) — one rhythm per doc per
  //    action, never two. Unknown share (nothing counts, or no window observed) ⇒ no tier.
  // ⚠️ `rhythm` is the ONLY way this function reads mode/threshold/driftUnit/gap/enforce: a
  //    direct `xForDoc` call here would read the rhythm WITHOUT its tier, in silence.
  const pressure = volume === undefined ? null : costPure.shareOf(volume.session, volume.window);
  // ⚠️ ONE resolution of `tiers` per doc per action, ONLY when the volume is counted (`volume`
  //    absent = no word armed the count, so no tier can exist): `declared` feeds the state write,
  //    `active` the rhythm. Resolving twice was measured as the one redundant cascade walk.
  const tiers = new Map();
  const tiersOf = (doc) => {
    let found = tiers.get(doc);
    if (found === undefined) {
      const declared = tiersForDoc(config, decls[doc], src(doc));
      found = { declared, active: costPure.activeTier(declared, pressure) };
      tiers.set(doc, found);
    }
    return found;
  };
  const rhythm = (key, doc) => {
    const tier = pressure === null ? null : tiersOf(doc).active;
    return tier !== null && key in tier ? tier[key] : RHYTHM[key](config, decls[doc], src(doc));
  };
  // ── THE MOMENT OF THE ACTION (2026-09-23) — decided FIRST, and SILENTLY ──
  //    One action is decided TWICE: before it runs, then after it answered. Each doc belongs
  //    to exactly ONE of the two moments, so a doc of the other moment leaves THIS decision
  //    as if the matching half had never selected it — no delivery, no recall, no report.
  // 🛑 FIRST, before the target filter and `category`: otherwise a doc would be counted in
  //    `filteredOut`/`categoryOut` at BOTH moments, and the badge would announce one exclusion
  //    twice for a single action.
  const present = matched.filter((doc) => !otherMoment(config, decls[doc], src(doc), after));
  // ── GLOBAL FILTER BY TARGET (52): the discarded docs LEAVE the gesture ──
  //    Neither injected nor "recalled" (their counter is not reset) —
  //    exactly as if they had not matched; the call therefore advances the
  //    foreign counters as before (historical contract of the server filter).
  //    RETURNED in `filteredOut`: a filter that cuts silently = a mute hole.
  const filteredOut = present.filter((doc) => excludedTargetsFor(config, src(doc), toolName));
  // ── `category` (never merged with `filteredOut`: two DISTINCT reasons a doc
  //    left the gesture — filter ≠ category — same principle as filter ≠
  //    cadence documented above). Evaluated on what the target filter left. ──
  // ⚠️ SETS, never `includes` inside `filter` (23/09/2026): that was a traversal inside a
  //    traversal on the matched docs — O(N²) the day a gesture matches many docs, and the
  //    complexity gate held it at its ceiling. Membership is now a lookup.
  const targetOut = new Set(filteredOut);
  const categoryLeft = present.filter(
    (doc) => !targetOut.has(doc) && categoryExcluded(config, decls[doc], src(doc), sessionCategories),
  );
  // ⚠️ AN IDENTITY RESTRICTION LEAVES SILENTLY (2026-10-07), like a `scope` that did not bite:
  //    a main-only doc leaving a sub-agent is the expected SHAPE of the fleet, never news — a
  //    badge on it would shout on every gesture of every agent. Only a restriction on DECLARED
  //    categories is reported, as before.
  const categoryOut = categoryLeft.filter((doc) => !categoryPure.namesIdentity(categoryForDoc(config, decls[doc], src(doc))));
  const leftOut = new Set(filteredOut.concat(categoryLeft));
  // ── THE ANSWER'S FILTER, after the action only — SILENT like a `scope` that did not bite:
  //    the doc simply does not concern this answer, nothing was excluded by a setting.
  //    `responseForDoc` is never `null` here: after the answer, only docs waiting for one
  //    are still present.
  const kept = present.filter((doc) => !leftOut.has(doc)
    && !(after !== undefined && responseRefuses(responseForDoc(config, decls[doc], src(doc)), after.response)));
  const matchedSet = new Set(kept);
  const next = {};
  let changed = false;

  // ⚠️ INDEPENDENT COUNTERS PER DOC (same doctrine as legacy-mcp-inject.js per
  //    server): this call is "foreign" to any doc already seen and NOT matched
  //    here — its counter only advances if ITS mode is smart.
  // ⚠️ NO `entry.sinceLastCall || 0` nor `entry.seen` guard here: the state
  //    entries are ALWAYS written by decide() as { seen: true, sinceLastCall: n }
  //    — a guard on a state we alone write = equivalent mutant.
  // ⚠️ The foreign-tool counter only advances for the 'tool' unit: a
  //    doc with driftUnit 'turn' measures its drift via turnCount (no state to
  //    increment here) — incrementing it anyway = dead disk writes.
  for (const doc of Object.keys(prev)) {
    const entry = prev[doc];
    // 🛑 AFTER THE ANSWER, NOTHING DRIFTS: the action was ALREADY counted when it was decided
    //    before it ran. Ticking again here would count every action twice, and a `smart` doc
    //    would come back after half its threshold — silently, for the whole fleet.
    if (after === undefined && !matchedSet.has(doc) && entry && rhythm('mode', doc) === 'smart'
      && rhythm('driftUnit', doc) === 'tool') {
      // 🛑 PROPAGATE THE EXISTING ENTRY — NEVER REBUILD IT FIELD BY FIELD (2026-08-23).
      //    A foreign action changes ONE quantity: the drift counter. Writing an object
      //    LITERAL here re-declares the WHOLE entry, so every field absent from the
      //    literal is DROPPED, silently, with nothing red anywhere.
      //    THE DEFECT THIS FIXES: `denied` was lost. That flag IS the anti-loop — this
      //    file states in bold "a block is NEVER followed by a block" and anchors the
      //    guarantee in it. Any tool call not matching the document erased it, so the
      //    gesture the agent redoes was refused a SECOND time with no successful pass in
      //    between. MEASURED against the independent model: 28 of 1,024 decisions
      //    diverged, ALL in the same direction (engine `deny`, model `allow`), and the
      //    three conditions (`enforce` + `smart` + driftUnit `tool`) are met in production.
      //    `turn` was lost by the same gesture; the spread restores it too.
      // ⚠️ THE SPREAD IS OBLIGATORY, and it is not a style choice: it is what makes the
      //    entry's shape OPEN. A field added tomorrow (another memory of the alternation,
      //    another anchor) survives a foreign action BY CONSTRUCTION, instead of being
      //    born inert the way `denied` was. A literal only ever knows the fields that
      //    existed the day it was written.
      // 🛑 `seen` is NOT restated: it is `true` in every entry decide() writes, so
      //    spelling it out again would be an equivalent mutant AND would re-introduce the
      //    very habit this comment forbids.
      next[doc] = { ...entry, sinceLastCall: entry.sinceLastCall + 1 };
      changed = true;
    } else {
      next[doc] = entry;
    }
  }

  // Per-DOC decision on the state from BEFORE (unaffected by this call), then
  // reset of its counter — matched = "recalled", injected or not.
  // ── THE ALTERNATION IS A PROPERTY OF THE ACTION (2026-08-24) ──────────
  // 🔴 PRODUCTION DEFECT THIS CLOSES, measured: THREE consecutive refusals of the
  //    same gesture while EVERY document individually honoured "never twice in a
  //    row". Two `enforce` docs whose flags sit in ANTIPHASE block on alternating
  //    actions, and an action refuses as soon as ONE of them blocks ⇒ the gesture
  //    is refused FOR EVER. One gesture matching only one of the two is enough to
  //    create the offset.
  // 🛑 THE GUARANTEE BELONGS TO THE GESTURE THE AGENT REDOES, never to the
  //    bookkeeping of a document. So the question asked here is about the ACTION:
  //    "did any of the documents biting me refuse the previous time?" — if so, this
  //    action may not refuse, whichever document it was. Refusing per document was
  //    the right rule stated about the wrong object, and it made the framework able
  //    to deny a workflow permanently, in silence.
  // ⚠️ Clearing then happens for ALL of them at once (`blocked` stays empty, so
  //    every matched enforce doc is written back with `denied: false`), which is
  //    what REALIGNS the phases instead of merely skipping one refusal.
  const previouslyDenied = kept.some((doc) => rhythm('enforce', doc)
    && prev[doc] && prev[doc].denied === true);
  const inject = [];
  // Docs that REFUSE the gesture on THIS call (alternation: cf below).
  const blocked = [];
  /** @type {{doc: string, share: (string|null)}[]} */
  const crossed = [];
  for (const doc of kept) {
    // ⚠️ No default object `|| { seen: false, … }`: equivalent ObjectLiteral
    //    mutant ({} gives the same falsy values). The ternaries on `entry` suffice.
    const entry = prev[doc];
    // ⚠️ A SINGLE smart decision point: the drift (`since`) is measured
    //    in the doc's UNIT — 'tool' = sinceLastCall counter (historical),
    //    'turn' = turns elapsed since the last delivery (turnCount - entry.turn).
    //    shouldInjectFor remains the ONLY judge (never a smart duplicated per unit).
    const since = rhythm('driftUnit', doc) === 'turn'
      ? (entry ? turnCount - entry.turn : 0)
      : (entry ? entry.sinceLastCall : 0);
    // ── `gap` (2026-12-03, § O): a RE-delivery also waits for a distance in VOLUME since this
    //    doc's last delivery (`entry.at`, the context's count when it was last delivered).
    // 🛑 ANDED with the cadence, NEVER on a first delivery (no `entry.at` yet): it can only space
    //    out repetitions. No volume reading (nothing armed the count) ⇒ the cadence alone decides.
    const gap = rhythm('gap', doc);
    const spaced = gap === null || volume === undefined || !entry || entry.at === undefined
      || costPure.gapMet(gap, volume.session - entry.at, volume.window);
    // ── `enforce: "lock"` (2026-12-03, § O) — the extreme tier: EVERY gesture the doc bites is
    //    refused, and the doc is delivered with each refusal (a refusal without its order would be
    //    a mute wall). Cadence and `gap` do not apply: a lock that stayed quiet would not hold.
    // 🛑 NO ALTERNATION, ON PURPOSE, and it still terminates: every refused gesture adds the doc
    //    to the context, so compaction comes in a finite number of gestures and releases the tier
    //    (the pressure falls to zero). What the doc's `scope`/`exclude` let through — repairing the
    //    docs — never bites, so it passes. Only a tier can carry it (`frontmatter.tiersFormError`).
    const locks = after === undefined && rhythm('enforce', doc) === LOCK;
    const injects = locks || (spaced && shouldInjectFor(rhythm('mode', doc), entry ? entry.seen : false, since, rhythm('threshold', doc)));
    if (injects) inject.push(doc);
    // ── ALTERNATION OF THE BLOCK (05/08/2026) ─────────────────────────
    // 🛑 UNIVERSAL RULE: **a block is NEVER followed by a block.**
    //    The gesture the agent redoes right after ALWAYS passes, whatever
    //    the mode; then the cadence resumes its normal course.
    //    That, and nothing else, is what makes an infinite loop impossible —
    //    so `dumb` becomes legitimate too (block, pass, block, pass).
    // ⚠️ Do not confuse it with "the doc is no longer injected": in `dumb` it
    //    is re-injected on every call, only the REFUSAL alternates.
    // 🛑 AFTER THE ANSWER, NOTHING IS REFUSED: the action already ran, so a refusal could
    //    only land on the NEXT, unrelated action — and the answer is content no one here
    //    controls. `validate` refuses `enforce` + `response`; this is the engine's half, for
    //    the config nothing validates at runtime.
    if (after === undefined && injects && rhythm('enforce', doc) && (locks || !previouslyDenied)) {
      blocked.push(doc);
    }
    // ⚠️ Write the state ONLY if the mode consumes it: a `dumb` doc always
    //    injects and never reads seen/sinceLastCall — tracking it would be a
    //    disk write per call for nothing (the migrated corpus is 100% dumb).
    // ⚠️ An `enforce` doc MUST write its state EVEN in `dumb`: it is the
    //    `denied` flag that guarantees the alternation. Without it, dumb would re-block
    //    endlessly. Docs without `enforce` keep the behaviour from BEFORE,
    //    byte for byte (no write in dumb) — parity intact, differentials green.
    const enf = rhythm('enforce', doc);
    // ⚠️ A `gap` doc MUST keep its state even in `dumb`: `at` is its memory of the last delivery.
    const gapped = gap !== null && volume !== undefined;
    // ⚠️ A doc with `tiers` MUST keep its state even in `dumb`: a tier may switch it to `once` or
    //    `smart`, which read what it remembers — a `dumb` doc that never noted being seen would
    //    come back once more the moment the pressure rises, exactly when it must not.
    const tiered = volume !== undefined && tiersOf(doc).declared !== null;
    if (rhythm('mode', doc) !== 'dumb' || enf || gapped || tiered) {
      // `turn` memorised at EVERY recall = "last delivery" timestamp,
      // a SINGLE state shape (never 2 forms depending on the unit). In pure
      // 'tool' unit (turnCount=0 constant), `entry.turn !== turnCount` NEVER
      // triggers an extra write — perf parity intact.
      // ⚠️ A `gap` doc held back by its distance is NOT recalled: its ticks keep running, so it
      //    comes back as soon as the distance is covered instead of starting its count over.
      next[doc] = spaced || locks ? { seen: true, sinceLastCall: 0, turn: turnCount } : { ...entry };
      // ⚠️ `denied` exists ONLY on enforce docs: the shape of the others does not
      //    move by a single byte (the parity differentials compare the state).
      if (enf) next[doc].denied = blocked.includes(doc);
      // ⚠️ `at` exists ONLY on `gap` docs (same parity reason), moved on a DELIVERY only and
      //    CARRIED otherwise (the recall above rebuilds the entry). Never invented: no delivery
      //    known ⇒ no `at` ⇒ the distance cannot withhold (the cadence alone decides).
      const at = gapped ? (injects ? volume.session : entry && entry.at) : undefined;
      if (at !== undefined) next[doc].at = at;
      // ⚠️ `tier` exists ONLY on `tiers` docs (same parity reason): the share of the tier the doc
      //    was decided under, absent below every tier. A change is a CROSSING, reported once per
      //    doc and per regime (`tier-crossed`), at the first action the new regime applies to it.
      if (tiered) {
        const reached = tiersOf(doc).active;
        if (reached === null) delete next[doc].tier;
        else next[doc].tier = reached.share;
        if ((entry ? entry.tier : undefined) !== next[doc].tier) crossed.push({ doc, share: reached === null ? null : reached.share });
      }
      if (!entry || entry.sinceLastCall !== next[doc].sinceLastCall || entry.turn !== next[doc].turn
        || (enf && entry.denied !== next[doc].denied) || (gapped && entry.at !== next[doc].at)
        || (tiered && entry.tier !== next[doc].tier)) changed = true;
    }
  }

  // ⚠️ THREE decisions, never four again (05/08/2026): nothing to inject =
  //    `none` · an `enforce` doc has bitten = `deny` · otherwise `allow`. There is
  //    nothing to decide when nothing is injected: blocking without delivering the knowledge
  //    would be a mute wall — the worst of both worlds.
  const decision = inject.length === 0
    ? 'none'
    : blocked.length > 0
      ? 'deny'
      : 'allow';

  // 🔴 WHAT THE LOCK-LESS PATH IS ALLOWED TO DELIVER — the fix the TLA+ spec proved
  //    sufficient (`TransportCandidateFix.cfg`), applied 2026-08-20.
  //    THE DEFECT: without the lock a caller may DELIVER but must NOT WRITE. A `once`
  //    document delivered and never recorded is re-decided as fresh by the NEXT action's
  //    leader, and delivered a SECOND time. It only happens under contention, so it
  //    surfaces rarely and unpredictably — a flaky PROGRAM, the kind that bites once
  //    every few months and that nobody can reproduce on demand.
  // 🛑 THE CURE IS NOT "let the fallback write": that would break `NoWriteWithoutLock`,
  //    which is the entire reason the lock exists. The cure is to deliver only what stays
  //    correct WITHOUT a record.
  // ⚠️ `once` AND ONLY `once`, deliberately — the model proved THIS subset sufficient, and
  //    a broader filter would change more behaviour than the proof covers. `dumb` is
  //    re-decided at every action, so re-delivery is its CONTRACT, not a defect.
  // ⚠️ NOTHING IS LOST, it is DELAYED: the fallback writes nothing, so the document stays
  //    unseen and the next action delivers it under the lock. That is what keeps liveness,
  //    and the spec checks it (`NeverConsumedWithoutDelivery`).
  // 🛑 The cadence lives HERE and nowhere else: `pretool-core` must never re-derive this
  //    subset — a second resolution of the same rule diverges (paid twice: ㊱, ㊳).
  const injectLockless = inject.filter((doc) => rhythm('mode', doc) !== 'once');

  // 🛑 THE LOCK-LESS PATH NEVER REFUSES — not "refuses less often": NEVER (2026-08-20).
  //    THE REASON IS THE ANTI-LOOP, AND IT IS AN ANCHOR IN THE STATE. "A block is never
  //    followed by a block" — the guarantee that makes `enforce` usable at all — is carried
  //    by the `denied` flag written a few lines above INTO THE STATE. This path may not
  //    write (that is the whole reason the lock exists), so a `deny` emitted here leaves NO
  //    trace: the redone action is re-decided from the same state and refused AGAIN. While
  //    the contention lasts the agent is walled in with no way out — precisely the infinite
  //    block the alternation was built to forbid.
  // ⚠️ NOTHING IS WEAKENED: the document is still DELIVERED (informative), and the refusal
  //    lands on the NEXT action, under the lock, WITH its memory. The gate is fail-OPEN by
  //    contract — a dead hook lets everything through, and a degraded path must behave like
  //    one rather than like a wall that cannot count to two.
  // 🛑 THIS ALSO REMOVED A BRANCH WHOSE SEMANTICS NO TEST COULD TELL APART: `blocked.every`
  //    survived mutation as `blocked.some` (99.52 %, 1/210) because the two differ only when
  //    two `enforce` docs of different modes bite on one action. The right move was not to
  //    write a test for it — a survivor is KILLED or ELIMINATED, and testing useless code
  //    freezes it for ever. Proof it is gone for the right reason: cell ⑤ of
  //    `transport-conformance.test.js`, seen RED on the previous engine.
  // 🛑 Computed HERE, next to `decision`, and never re-derived by a caller: two readings of
  //    one cadence rule diverge, and this repo has paid that twice.
  const decisionLockless = injectLockless.length === 0 ? 'none' : 'allow';

  return { decision, inject, injectLockless, decisionLockless, state: next, changed, filteredOut, categoryOut, crossed };
}

/**
 * THE gate's decision: `decideOver`, with `cost` resolved around it (2026-11-09).
 * 🛑 A DOC THAT WATCHES A VOLUME CANNOT BE PART OF IT: the action is first decided WITHOUT such
 *    docs, and only that decision is measured. It is a dry run — `decideOver` is PURE — so it
 *    consumes nothing, and the final decision is taken ONCE over the docs that belong in it.
 * ⚠️ A WATCHER BELOW ITS LEVEL LEAVES AS IF IT HAD NOT MATCHED: same silence as a `scope` that did
 *    not bite, and its drift keeps accumulating like any doc this action ignored.
 * ⚠️ NO WATCHER ⇒ the exact call and the exact result of before this word existed (parity).
 *
 * @param {object} config
 * @param {object} decls
 * @param {string[]} matched
 * @param {object} state
 * @param {number} [turnCount]
 * @param {Object<string,string>} [owners]
 * @param {string} [toolName]
 * @param {{categories?: string[], measured?: string[]}} [sessionCategories]
 * @param {{response: *}} [after]
 * @param {{size: (doc: string) => number, session: number, window?: (number|null)}} [meter] - the size of each doc,
 *   what the session already received and the compaction window in characters (`null`/absent =
 *   unknown, 2026-12-03). ABSENT = nothing to read: every watcher stays below.
 * @returns {ReturnType<typeof decideOver> & {meter?: {gesture: number, session: number, awake: string[]}}}
 */
function decide(config, decls, matched, state, turnCount, owners, toolName, sessionCategories, after, meter) {
  // `volume` = the context's count BEFORE this action, for `gap` (undefined = nothing armed the count).
  const volume = meter ? { session: meter.session, window: meter.window } : undefined;
  const over = (docs) => decideOver(config, decls, docs, state, turnCount, owners, toolName, sessionCategories, after, volume);
  const levelOf = (doc) => costForDoc(config, decls[doc], owners ? owners[doc] : undefined);
  // 🛑 AFTER THE ANSWER NOTHING WATCHES: the volume was read when the action was decided.
  const watchers = after === undefined ? matched.filter((doc) => levelOf(doc) !== null) : [];
  if (watchers.length === 0) return over(matched);
  const watching = new Set(watchers);
  const size = meter ? meter.size : () => 0;
  const gesture = costPure.total(over(matched.filter((doc) => !watching.has(doc))).inject, size);
  /** @type {{gesture: number, session: number, share?: (number|null)}} */
  const reading = { gesture, session: (meter ? meter.session : 0) + gesture };
  // ⚠️ `share` (2026-12-03) joins the reading ONLY when a watcher declares a `share` level: every
  //    other reading keeps its exact shape (parity). `null` = the window is unknown, which crosses
  //    nothing — inert and said, never guessed.
  if (watchers.some((doc) => 'share' in levelOf(doc))) reading.share = costPure.shareOf(reading.session, meter ? meter.window : null);
  const awake = new Set(watchers.filter((doc) => costPure.crossed(levelOf(doc), reading)));
  return {
    ...over(matched.filter((doc) => !watching.has(doc) || awake.has(doc))),
    meter: { ...reading, awake: [...awake] },
  };
}

// Short label of an injected doc (user-only systemMessage) — EXACT REPLICA of
// protect-files.js's docLabel (FIRST [source: …] tag otherwise markdown title,
// '' if nothing). ⚠️ Parity before correctness: even though the FIRST marker may come
// from the CONTENT of a doc (61 measured), we keep the old behaviour —
// "improving" the label = a behaviour change shipped on the sly (decision 8).
function docLabel(doc) {
  // ⚠️ No `|| ''` before String(): String(null) = 'null' matches neither tag nor
  // title → same output '' — the guard would be an equivalent mutant.
  const s = String(doc);
  const src = s.match(/\[source:\s*([^\]]+)\]/);
  if (src) return src[1].split(/[\\/]/).pop().replace(/\.md$/, '');
  // ⚠️ MANDATORY SPACE AFTER THE `#` — REAL BUG fixed on 06/08/2026.
  //    The old form `^#\s*(.+)$` accepted a `#` glued to the text, so it
  //    took the SEAL FOOTER `###FIN:7426e64b###` for a title: the badge
  //    of a split doc displayed "📄 doc: ##FIN:7426e64b###" instead of the
  //    document's name. The first piece does not carry the `[source:]` tag
  //    (it lives at the END of the document), so this fallback was genuinely
  //    reached — it was not a theoretical case.
  // ⚠️ COMPLIANT WITH COMMONMARK, this is not a home-made choice: "the opening
  //    sequence of # characters must be followed by spaces or tabs, or by the
  //    end of line". `###FIN:xxx###` is therefore NOT an ATX heading. NEVER
  //    loosen this regex to "catch more titles": it would once again
  //    catch our own transport markers.
  const title = s.match(/^#{1,6}[ \t]+(.+)$/m);
  return title ? title[1].slice(0, 40) : '';
}

module.exports = { decide, docLabel, modeForDoc, thresholdForDoc, driftUnitForDoc, enforceForDoc, excludedTargetsFor, categoryForDoc, categoryExcluded, responseForDoc, costForDoc, gapForDoc, tiersForDoc };
