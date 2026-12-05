// ═══════════════════════════════════════════════════════════════════════
// cost-pure.js — what `cost` means: the volume an action delivers. Pure, ZERO I/O.
// ═══════════════════════════════════════════════════════════════════════
// 🔑 WHY A WORD OF THE LANGUAGE AND NOT A BUDGET FEATURE (2026-11-09): "above N, do X" would only
//    serve the X someone foresaw. ctxroute publishes the FACT (how much this action delivers) and
//    the adopter writes the reaction as an ordinary doc: warn, instruct, `enforce`, or nothing.
// 🛑 IT NEVER REDUCES A DELIVERY. A threshold only decides whether the doc that DECLARES it joins
//    the action. Everything else is delivered exactly as if this word did not exist.
// 🛑 THE UNIT IS THE CHARACTER, the only one the engine knows exactly. A token count depends on
//    the model, so it belongs to whoever writes the threshold, never to this file.
// ⚠️ A DOC THAT DECLARES `cost` IS NOT PART OF WHAT IT MEASURES: the reading has to exist before
//    deciding whether such a doc joins, or its own size would make the answer depend on itself.

'use strict';

const LEVELS = () => ['gesture', 'session', 'share'];

/**
 * A SHARE of the compaction window, written `"N%"` (0 < N ≤ 100, decimals allowed), as a number;
 * `null` for any other form. ONE reading of the form, shared by `cost.share`, `gap.share` and
 * `tiers[].share` (2026-12-03): three parsers of one notation would diverge.
 * @param {*} v
 * @returns {number|null}
 */
function percent(v) {
  const m = typeof v === 'string' ? /^(\d+(?:\.\d+)?)%$/.exec(v) : null;
  const n = m ? Number(m[1]) : 0;
  return n > 0 && n <= 100 ? n : null;
}

/**
 * The share of the window a volume of characters fills, in %, or `null` when the window is unknown.
 * 🛑 UNKNOWN IS NEVER GUESSED: no observation of the window ⇒ `null`, and every level, gap or tier
 *    that reads a share stays INERT — said by `explain`/`doctor`, never replaced by a default.
 * @param {number} chars
 * @param {number|null|undefined} windowChars - the compaction window, in characters
 * @returns {number|null}
 */
function shareOf(chars, windowChars) {
  return typeof windowChars === 'number' && windowChars > 0 ? (chars * 100) / windowChars : null;
}

/**
 * The form of `cost`: `{"gesture": N}`, `{"session": N}` (characters, a whole number above zero)
 * and/or `{"share": "N%"}` (of the compaction window, 2026-12-03).
 * @param {*} v
 * @returns {string|null} the refusal, or null when well formed
 */
// Stryker disable StringLiteral: labels = communication (cf frontmatter.validate).
function formError(v) {
  if (Object(v) !== v || Array.isArray(v)) {
    return '`cost` must be an INLINE JSON object, e.g. cost: {"gesture": 40000} — `gesture`/`session` in characters, `share` as "N%"';
  }
  const unknown = Object.keys(v).filter((k) => !LEVELS().includes(k));
  if (unknown.length) return `\`cost\`: unknown key(s) ${unknown.join(', ')} (known: gesture, session, share)`;
  const present = Object.keys(v);
  if (present.length === 0) return '`cost` must carry `gesture`, `session` and/or `share` — an empty threshold says nothing';
  if (present.some((k) => k !== 'share' && (!Number.isInteger(v[k]) || v[k] < 1))) {
    return '`cost`: `gesture`/`session` must be a whole number of characters, 1 or more';
  }
  if ('share' in v && percent(v.share) === null) return '`cost`: `share` must be a percentage of the compaction window, "N%" with 0 < N <= 100';
  return null;
}
// Stryker restore StringLiteral

/**
 * @param {string[]} docs
 * @param {(doc: string) => number} size
 * @returns {number} the characters these docs carry
 */
function total(docs, size) {
  return docs.reduce((sum, doc) => sum + size(doc), 0);
}

/**
 * A level is crossed when the reading is strictly ABOVE it: a threshold is what still fits.
 * ⚠️ `share` compares a PERCENTAGE, and an unknown share (`null`) crosses nothing (inert, never guessed).
 * @param {Record<string, *>} level - `{gesture?, session?, share?}`
 * @param {{gesture: number, session: number, share?: (number|null)}} reading
 * @returns {boolean} true as soon as ONE declared level is crossed
 */
function crossed(level, reading) {
  const bound = (k) => (k === 'share' ? percent(level[k]) : level[k]);
  return LEVELS().some((k) => k in level && typeof reading[k] === 'number' && reading[k] > bound(k));
}

/**
 * Is at least one doc above its level really delivered? A cadence may still hold it back.
 * @param {string[]} delivered
 * @param {string[]} awake
 * @returns {boolean}
 */
function delivers(delivered, awake) {
  const above = new Set(awake);
  return delivered.some((doc) => above.has(doc));
}

/**
 * The words that read the volume a context received: a doc declaring one of them needs the count.
 * 🛑 IF YOU ADD A WORD THAT READS THE VOLUME, it goes HERE, or the count stays off and the word
 *    reads zero for ever, in silence.
 * @returns {string[]}
 */
const VOLUME_WORDS = () => ['cost', 'gap', 'tiers'];

/**
 * Does anything in this installation read the volume? Off means no reading and no state write.
 * ⚠️ EVERY PLACE A WORD CAN BE DECLARED (2026-12-03, point ⑤ of § O): the docs this action
 *    collected, `defaults.{source}`, the SKILL entries of the config (a skill's decl is only
 *    collected when it matches) and the global stage. A watcher seen only when it matches would
 *    leave every other action of the context uncounted, so its reading would be LOW.
 * ⚠️ The MCP corpus is read only on an MCP action: its docs are handed in by the caller
 *    (`collect-core.volumeWatched`), this function stays pure.
 * @param {object} config
 * @param {Record<string, object>} decls
 * @returns {boolean}
 */
function watched(config, decls) {
  const declares = (d) => Object(d) === d && VOLUME_WORDS().some((w) => w in d);
  const cfg = Object(config);
  return Object.values(decls).some(declares) || Object.values(cfg.defaults || {}).some(declares)
    || Object.values(cfg.skills || {}).some(declares) || GLOBAL_VOLUME_KEYS().some((k) => k in cfg);
}

/**
 * The GLOBAL stage of the volume words, under its config key (`cost` has none).
 * 🛑 A WORD'S GLOBAL STAGE IS READ UNDER ITS OWN KEY, never under the word's name: reading `gap`
 *    at the root of the config left a lone `defaultGap` with the count OFF, i.e. inert in silence
 *    (2026-12-03). `frontmatter.test.js` confronts this list with the registry's `global`.
 * @returns {string[]}
 */
const GLOBAL_VOLUME_KEYS = () => ['defaultGap', 'defaultTiers'];

/**
 * The line a delivered `cost` doc carries, so that its reader knows the numbers and what to move.
 * @param {{gesture: number, session: number, share?: (number|null)}} reading
 * @param {string[]} docs - what this action delivers besides the `cost` docs
 * @param {(doc: string) => number} size
 * @param {Record<string, string>} labels
 * @returns {string}
 */
function report(reading, docs, size, labels) {
  const heaviest = [...docs].sort((a, b) => size(b) - size(a)).slice(0, 3)
    .map((doc) => `${labels[doc]} ${size(doc)} c`);
  const share = typeof reading.share === 'number' ? ` (${Math.floor(reading.share)}% of the compaction window)` : '';
  return `[cost: this action ${reading.gesture} c, since the last compaction ${reading.session} c${share}, heaviest: ${heaviest.join(', ')}]`;
}

// ── `gap` (2026-12-03, § O) — a RE-delivery also waits for a distance in VOLUME ─────────────
// 🔑 ANDED with the doc's cadence (`threshold`/`driftUnit`): the doc comes back only when its ticks
//    AND every declared distance since its LAST DELIVERY are covered. It never touches a first
//    delivery, so it can only space out repetitions, never hide knowledge a context never had.
// 🛑 AN UNKNOWN WINDOW NEVER WITHHOLDS: a `share` distance that cannot be measured is not applied
//    (the cadence alone decides) — the opposite choice would silence a doc for lack of a sensor.
const GAP_KEYS = () => ['chars', 'share'];

/**
 * The form of `gap`: `{"chars": N}` (a whole number of characters) and/or `{"share": "N%"}`.
 * @param {*} v
 * @returns {string|null} the refusal, or null when well formed
 */
// Stryker disable StringLiteral: labels = communication (cf frontmatter.validate).
function gapFormError(v) {
  if (Object(v) !== v || Array.isArray(v)) {
    return '`gap` must be an INLINE JSON object, e.g. gap: {"chars": 20000} — `chars` in characters and/or `share` as "N%"';
  }
  const unknown = Object.keys(v).filter((k) => !GAP_KEYS().includes(k));
  if (unknown.length) return `\`gap\`: unknown key(s) ${unknown.join(', ')} (known: chars, share)`;
  if (Object.keys(v).length === 0) return '`gap` must carry `chars` and/or `share` — an empty gap says nothing';
  if ('chars' in v && (!Number.isInteger(v.chars) || v.chars < 1)) return '`gap`: `chars` must be a whole number of characters, 1 or more';
  if ('share' in v && percent(v.share) === null) return '`gap`: `share` must be a percentage of the compaction window, "N%" with 0 < N <= 100';
  return null;
}
// Stryker restore StringLiteral

/**
 * Is every distance a doc's `gap` declares covered?
 * @param {{chars?: number, share?: string}|null} gap - the resolved `gap`, `null` = none declared
 * @param {number} since - characters the context received since the doc's last delivery
 * @param {number|null|undefined} windowChars - the compaction window in characters, if known
 * @returns {boolean}
 */
function gapMet(gap, since, windowChars) {
  if (gap === null) return true;
  if ('chars' in gap && since < gap.chars) return false;
  const share = shareOf(since, windowChars);
  return !('share' in gap) || share === null || share >= Number(percent(gap.share));
}

// ── `tiers` (2026-12-03, § O) — the rhythm of a doc under the PRESSURE of the context ──────────
// 🔑 The tier in force REPLACES the doc's resolved `mode`/`threshold`/`driftUnit`/`gap`/`enforce`
//    (only the keys it declares; gate.js applies it). It can only change WHEN a doc comes BACK:
//    every mode delivers a doc never seen and `gap` never holds a first delivery, so no tier can
//    take knowledge away from a context that never had it.
// 🛑 AN UNKNOWN SHARE (no window observed) MEANS NO TIER: the base rhythm decides, said by explain.

/**
 * The tier in force: the one with the HIGHEST `share` the context has reached (≥), or `null`.
 * @param {Array<{share: string}>|null} tiers - the resolved `tiers`, `null` = none declared
 * @param {number|null} share - the share of the window the context holds before this action
 * @returns {{share: string}|null}
 */
function activeTier(tiers, share) {
  if (tiers === null || share === null) return null;
  let best = null;
  for (const tier of tiers) {
    const at = percent(tier.share);
    if (at !== null && share >= at && (best === null || at > Number(percent(best.share)))) best = tier;
  }
  return best;
}

module.exports = { formError, total, crossed, delivers, watched, report, VOLUME_WORDS, GLOBAL_VOLUME_KEYS, percent, shareOf, gapFormError, gapMet, activeTier };
