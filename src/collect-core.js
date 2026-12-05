// ═══════════════════════════════════════════════════════════════════════
// COLLECTION — SINGLE SOURCE of "which docs for this payload?"
// ═══════════════════════════════════════════════════════════════════════
//
// ⚠️ EXTRACTED from pretool-core.js on 31/07/2026 for `explain.js`. EXACT REASON:
//    the introspection tool MUST question EXACTLY what the gate
//    executes. A 2nd implementation of the collection would diverge — and that is
//    PRECISELY the bug that `explain` exists to make impossible
//    (REFACTOR-PLAN §E: a whole session lost to reimplementing the
//    engine by hand, 3 false probes, a FALSE conclusion about the engine).
//    Two callers, one single piece of code: divergence no longer has anywhere to be born.
//
// ⚠️ ZERO DECISION HERE. The collection lays down the CANDIDATES; `gate.js`
//    decides (cadence, dedup, ask). NEVER add a "practical" filter here:
//    the gate and explain would see two realities, which is the only
//    failure this tool could not catch up with.
//
// ⚠️ The ORDER of the ADAPTERS registry is MEANINGFUL (concatenation order,
//    and file→tool dependency: toolAdapter reuses acc.decls/bodies laid down
//    by fileAdapter). Iterate ADAPTERS as is, never a sorted copy.
//
// ⚠️ I/O assumed (the adapters read the fleet): this module is therefore
//    NEVER mutated by Stryker and is imported by NO pure module.
// ═══════════════════════════════════════════════════════════════════════

'use strict';

const fs = require('fs');
const { ADAPTERS } = require('./source-adapters');
const paths = require('./paths');

// User config — fail-open: absent/unreadable = framework defaults
// (behaviour identical to the gate: the framework stays ACTIVE without a config).
function loadConfig() {
  try {
    return JSON.parse(fs.readFileSync(paths.configPath(), 'utf8'));
  } catch {
    return {};
  }
}

// Empty accumulator at the CONTRACT of the registry (cf source-adapters.js header).
function emptyAcc() {
  return { matched: [], decls: {}, bodies: {}, labels: {}, owner: {}, meta: {} };
}

/**
 * Collects ALL the sources for a given payload.
 * @param {any} config  - user config (loadConfig()).
 * @param {any} payload - { toolName, toolInput, cwd } — NEUTRAL shape,
 *                           never the raw payload of a harness (the sources
 *                           know no dialect, CI gate).
 * @returns {{ matched: string[], decls: Object<string,any>, bodies: Object<string,string>, labels: Object<string,string>, owner: Object<string,string>, meta: any }} acc
 */
function collectAll(config, payload) {
  const acc = emptyAcc();
  for (const a of ADAPTERS) a.collect(config, payload, acc);
  return acc;
}

/**
 * Does any declaration of this installation read the VOLUME a context received (`cost`, `gap`,
 * `tiers`)? When nothing does, nothing is counted and nothing is written (parity).
 * 🛑 THE WHOLE INSTALLATION, NEVER THE DOCS OF ONE ACTION (2026-12-03, point ⑤ of § O): the MCP
 *    corpus is only collected on an MCP action and a skill only when it matches, so a word they
 *    declare was invisible to every other action, and those actions went uncounted — a reading
 *    that can only be LOW, which keeps a pressure tier asleep while the context fills.
 * 🛑 ZERO WORK PER ACTION (2026-12-03): this runs on EVERY tool call of the fleet. Each root's answer
 *    is DERIVED once per version of that root (`corpus.deriveCorpus`, memo dropped by the same
 *    kernel event that drops the snapshot), so a warm daemon pays two map lookups, never a walk
 *    nor a parse. Only the config part is re-read, because the config is reloaded per action.
 * ⚠️ A doc is parsed only when its raw text names one of the words.
 * @param {object} config
 * @returns {boolean}
 */
function volumeWatched(config) {
  const costPure = require('./cost-pure');
  const { deriveCorpus } = require('./corpus');
  const { parse } = require('./frontmatter');
  const mentions = (text) => costPure.VOLUME_WORDS().some((w) => text.includes(w + ':'));
  const rootWatched = (dir, prefix) => deriveCorpus(dir, prefix, 'volume-watched', (corpus) =>
    costPure.watched({}, Object.fromEntries(corpus.filter((d) => mentions(d.text)).map((d) => [d.doc, parse(d.text).data]))));
  return costPure.watched(config, {}) || rootWatched(paths.fileDocsDir(), 'docs/') || rootWatched(paths.docsDir(), 'mcp/');
}

module.exports = { collectAll, loadConfig, emptyAcc, volumeWatched };
