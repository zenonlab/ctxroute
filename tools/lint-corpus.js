#!/usr/bin/env node
// ═══════════════════════════════════════════════════════════════════════
// I/O SHELL OF THE LINT — reads the disk, NORMALISES, delegates to lint.js
// ═══════════════════════════════════════════════════════════════════════
//
// ⚠️ The ONLY I/O point of the fleet audit. `lint.js` (pure) DECIDES, this
//    file only feeds it a state. Same separation as
//    legacy-mcp-inject.js / lib-pure.js — this is the CONDITION for mutating
//    the decision without noise, not a comfort.
//
// ⚠️ THE CENTRAL MAINTAINABILITY POINT — NORMALISATION lives HERE: this file
//    translates a doc into ONE uniform `declaration`, and `lint.js` ignores
//    where it comes from. That is what allowed changing the source WITHOUT
//    touching the core.
//    ⚠️ NEVER lift the notion "targeted by a rule" up into lint.js.
// 🛑 THESE LINES USED TO SAY "a trigger comes TODAY from
//    protected-paths.json, TOMORROW from its frontmatter" — fixed on
//    09/08/2026: the migration has been DONE since 27/07/2026. The
//    frontmatter is the UNIQUE source, `protected-paths.json` is an INERT
//    artefact nothing reads any more (the body of `collectDocs()` says so in
//    black and white 100 lines below: "NEVER go back to it"). The header
//    therefore taught the exact opposite of the file it introduces, to
//    whoever comes to modify it.
//
// ⚠️ DIAGNOSTIC, NOT A HOOK: it SCREAMS (exit ≠ 0) on ERROR. NEVER make it
//    fail-open like the hooks — a hook must be silent and non-blocking, a
//    diagnostic must shout. Opposite roles (cf doctor.js).
//
// Usage:
//   node lint-corpus.js                → level from the config (default warn)
//   node lint-corpus.js --level error  → override
//   node lint-corpus.js --quiet        → mute if healthy, screams on ERROR
// ═══════════════════════════════════════════════════════════════════════

'use strict';

const fs = require('fs');
const path = require('path');
const { analyze, applyFilter, shouldScream, DEFAULT_LEVEL } = require('../src/lint');
const frontmatter = require('../src/frontmatter');
const { readCorpus } = require('../src/corpus');
const { rulesFromCorpus } = require('../src/loader');

// ⚠️ The FILE doc fleet lives at the user's home (~/.claude/hooks/), NOT in
//    this repo: the framework is PUBLIC, it must depend on NOBODY's home
//    path. ⚠️ NEVER hardcode a maintainer path here, and never rebuild the
//    fleet root either — `paths.js` OWNS it (`fleetHooksDir`). This function
//    had its own `os.homedir()` under its own env var (`CTXROUTE_HOOKS_DIR`,
//    retired 21/08/2026): a second definition of one directory, which is the
//    `stateDir` defect paths.js exists to kill. Override = the paths.js one.
function hooksDir() {
  return require('../src/paths').fleetHooksDir();
}

function readJSON(p) {
  try {
    return JSON.parse(fs.readFileSync(p, 'utf8'));
  } catch {
    return null; // ⚠️ absent/unreadable file = empty state, never a crash.
  }
}

// 🛑 `extraireRegles()` WAS DELETED HERE on 09/08/2026 — MEASURED DEAD CODE.
//    It tolerated the 2 roots of `protected-paths.json` (array or
//    `{rules:[…]}`), the 15/07 trap. But that JSON stopped being a rule
//    source on 27/07/2026: `collectDocs()` reads
//    `rulesFromCorpus(readCorpus())`, and the function had NO caller left
//    (grep over the whole repo).
//    ⚠️ The liveness probe further down, however, remains INDISPENSABLE: it
//    is what prevents a hollow harness from announcing "0 problem".
function listMdFiles(root) {
  const out = [];
  const marcher = (d) => {
    let entrees;
    try {
      entrees = fs.readdirSync(d, { withFileTypes: true });
    } catch {
      return;
    }
    for (const e of entrees) {
      const f = path.join(d, e.name);
      if (e.isDirectory()) marcher(f);
      else if (e.name.endsWith('.md')) out.push(path.relative(root, f).split(path.sep).join('/'));
    }
  };
  marcher(root);
  return out;
}

/**
 * ⚠️ THE NORMALISATION. Returns a uniform `declaration`, whatever the source
 *    of the trigger.
 *  - frontmatter present  → it is AUTHORITATIVE (post-migration world);
 *  - otherwise            → we REBUILD it from protected-paths.json
 *                           (today's world).
 * ⚠️ The returned shape is EXACTLY the one `frontmatter.validate()` judges:
 *    a single authority on "is this declaration sound?".
 */
/**
 * Project folder names, derived from the skills' bare `match`/`rules` terms.
 * @param {any} config
 * @returns {string[]}
 */
function projectRoots(config) {
  const entries = Object.values((config && config.skills) || {});
  return [...new Set(entries.flatMap((entry) => bareTerms(entry)))];
}

/**
 * The bare `match`/`rules` terms of ONE skill entry, lowercase.
 * @param {any} entry
 * @returns {string[]}
 */
function bareTerms(entry) {
  if (!entry || typeof entry !== 'object') return [];
  const match = typeof entry.match === 'string' ? [entry.match] : Array.isArray(entry.match) ? entry.match : [];
  const rules = Array.isArray(entry.rules) ? entry.rules.map((r) => r && r.pattern) : [];
  const bare = [...match, ...rules].filter((term) => typeof term === 'string' && /^[\w.-]+$/.test(term));
  return bare.map((term) => term.toLowerCase());
}

function declarationOf(absolutePath, relativePath, rulesPerDoc) {
  let text = '';
  try {
    text = fs.readFileSync(absolutePath, 'utf8');
  } catch {
    return {};
  }
  const fm = frontmatter.parse(text);
  if (fm.hasFrontmatter) return fm.data;

  const rules = rulesPerDoc.get(relativePath);
  if (!rules || !rules.length) return {}; // no trigger → validate() will say so
  const patterns = rules.map((r) => r.pattern).filter((p) => typeof p === 'string');
  const decl = { match: patterns.length === 1 ? patterns[0] : patterns };
  const firstOne = rules[0];
  if (Array.isArray(firstOne.scope) && firstOne.scope.length) decl.scope = firstOne.scope;
  if (Array.isArray(firstOne.exclude) && firstOne.exclude.length) decl.exclude = firstOne.exclude;
  return decl;
}

/**
 * Does a doc carry a `[source: …]` tag HARDCODED in its body?
 *
 * ⚠️ THE ENGINE ADDS THAT TAG ITSELF on emission (`pretool-core.js`). Finding
 *    one in the FILE means a copy-paste of an injection — and the damage is
 *    visible nowhere: ① the doc arrives with its tag DUPLICATED; ② an agent
 *    READING this file drops a validly shaped label into the transcript, so
 *    the CANARY counts it as an injection that LANDED and stays GREEN even
 *    if the channel is DEAD (= ㉘ bis, measured on 08/08/2026).
 * 🛑 THIS IS THE FIX IN DATA, NOT IN THE ENGINE. The backlog planned to
 *    accept only labels REALLY emitted, which required a new state write in
 *    `emission-core` — the HOT path crossed by 12 processes on EVERY tool
 *    call of EVERY agent. The framework's extension contract says it: "a hole
 *    is fixed first in DATA, the engine as a LAST resort". 4 offending docs,
 *    0 line of engine.
 * 🛑 ANCHORED ON A WHOLE LINE — and this is NOT a style detail.
 *    My first pattern looked for the tag ANYWHERE in the text: it accused
 *    `canary.md` ON THE FIRST RUN on the real fleet, although that doc only
 *    EXPLAINS the marker ("the numerator no longer counts a bare
 *    `[source:`… `.md` as suffix or `skill/` as prefix"). **A doc that TALKS
 *    about the mechanism does not carry one.** The engine, for its part,
 *    always emits the tag ALONE ON ITS LINE: that is the signature of a
 *    copy-paste.
 *    ⚠️ NEVER re-widen this pattern "to be safe" — it would condemn the
 *    framework's documentation by itself, and a gate that accuses healthy
 *    content is the shortest path to a gate that gets disarmed.
 * ⚠️ The path shape is the one the canary accepts (`.md` / `skill/`): outside
 *    those two shapes no false green is possible, hence no defect to report.
 */
function hasSourceTag(absolutePath) {
  let text = '';
  try {
    text = fs.readFileSync(absolutePath, 'utf8');
  } catch {
    return false; // unreadable: the rest of the lint will say so, not this check
  }
  return text.split(/\r?\n/).some((l) => /^\[source:\s*[^\]]+(\.md|skill\/[^\]]*)\]$/.test(l.trim()));
}

// ⚠️ The wired MCP servers live in SEVERAL files (.claude.json AND .mcp.json
//    — 16 unique ones measured on 15/07, 8 + 14 with overlap). Reading only
//    one = under-counting in silence, hence missing servers without a doc.
function mcpServers(home) {
  const names = new Set();
  for (const f of ['.claude.json', '.mcp.json', path.join('.claude', 'settings.json')]) {
    const j = readJSON(path.join(home, f));
    for (const n of Object.keys((j && j.mcpServers) || {})) names.add(n);
  }
  return [...names];
}

function collectDocs() {
  const HOOKS = hooksDir();
  const DOCS = path.join(HOOKS, 'docs');
  const home = process.env.CTXROUTE_HOME || require('os').homedir();

  // ⚠️ UNIQUE SOURCE = THE FRONTMATTERS (27/07/2026). `protected-paths.json`
  //    was the truth of the OLD engine (`protect-files.js`), replaced by the
  //    single gate on 17/07 ⇒ the JSON is an INERT artefact. (NOTHING to do
  //    with Codex: its shells run on the NEW engine, hence on the
  //    frontmatters.) Reading it here would resurrect the double write
  //    sideways — the lint would demand a JSON entry for each doc, so the
  //    author would have to write twice again. NEVER go back to it: a doc
  //    declares its trigger in ITS frontmatter, in ONE single place.
  // ⚠️ Unreadable fleet (missing directory) = "I could not measure", NOT a
  //    stack trace: a diagnostic screams cleanly, the liveness probe below
  //    decides. A raw crash would be indistinguishable from a bug in the lint
  //    itself.
  let corpus = [];
  try {
    corpus = readCorpus(DOCS, 'docs/');
  } catch { /* left empty: the liveness probe takes care of it */ }
  const rules = rulesFromCorpus(corpus);

  // ⚠️ LIVENESS PROBE — a hollow harness triumphantly announces "0 problem".
  //    Mistake made twice on 15/07 (audit script filtering on `scope`, then
  //    `Array.isArray` on an object root). Without proof of having loaded
  //    something, a green result is worth NOTHING.
  if (!rules.length) {
    console.error(`🚨 lint-corpus: NO rule loaded from the frontmatters of ${DOCS}`);
    console.error('   The lint can prove NOTHING in this state (hollow harness). Check CTXROUTE_FLEET_HOOKS_DIR.');
    return null; // the caller sets exit code 2 — never `process.exit` (see below)
  }

  const rulesPerDoc = new Map();
  for (const r of rules) {
    if (!r || typeof r.doc !== 'string' || typeof r.pattern !== 'string') continue;
    if (!rulesPerDoc.has(r.doc)) rulesPerDoc.set(r.doc, []);
    rulesPerDoc.get(r.doc).push(r);
  }

  const onDisk = listMdFiles(DOCS).map((rel) => `docs/${rel}`);
  const docs = onDisk.map((rel) => ({
    filePath: rel,
    declaration: declarationOf(path.join(HOOKS, rel), rel, rulesPerDoc),
    tagSourceEnDur: hasSourceTag(path.join(HOOKS, rel)),
  }));

  // ⚠️ The mirror: a rule targeting a .md absent from the disk.
  const onDiskSet = new Set(onDisk);
  const ghostDocs = [...rulesPerDoc.keys()].filter((d) => !onDiskSet.has(d));

  // 🛑 BOTH ADDRESSES COME FROM `paths.js`, NEVER REBUILT HERE (2026-10-01). This
  //    line read `ctxroute-config.json` at the repo root, a file REMOVED on
  //    2026-08-24 when the configuration moved to the OS-conventional address —
  //    so the lint ran on an EMPTY config for five weeks: `filterList` (the
  //    declaration "this server is deliberately without a doc") and `lint.level`
  //    were never read, and it warned about servers the operator had excluded.
  //    Same for the MCP doc folder, which the config may declare elsewhere.
  const paths = require('../src/paths');
  const config = readJSON(paths.configPath()) || {};
  const docsMcpDir = paths.docsDir();
  let documentedServers = [];
  try {
    documentedServers = fs
      .readdirSync(docsMcpDir)
      .filter((f) => f.endsWith('.md'))
      .map((f) => f.replace(/\.md$/, ''));
  } catch {
    /* directory absent → no documented server, the lint will say so */
  }

  return {
    state: {
      docs,
      ghostDocs,
      mcpServers: mcpServers(home),
      documentedServers,
      // ⚠️ `filterList` IS the declaration "this server is deliberately
      //    without a doc" — we do not reinvent a 2nd field to say the same thing.
      declaredServers: Array.isArray(config.filterList) ? config.filterList : [],
      // ⚠️ A project root = a skill's BARE match term (a folder name, no `/`):
      //    that is how the fleet already names its projects, so no 2nd list.
      projectRoots: projectRoots(config),
    },
    level: (config.lint && config.lint.level) || DEFAULT_LEVEL,
    stats: { docs: docs.length, rules: rules.length },
  };
}

// ── Gate ─────────────────────────────────────────────────────────────
// 🛑 THE EXIT CODE IS SET, NEVER FORCED (2026-10-01): `process.exit` cut the
//    finding list on a POSIX pipe (CI log, `| tail`) — half a report reads as a
//    shorter one. This shell holds no handle, so it ends NATURALLY once its
//    streams drained, with the code set below (Node's documented alternative).
function lint() {
  const QUIET = process.argv.includes('--quiet');
  const iLevel = process.argv.indexOf('--level');
  const collected = collectDocs();
  if (!collected) {
    process.exitCode = 2;
    return;
  }
  const { state, level, stats } = collected;
  const findings = applyFilter(analyze(state), iLevel !== -1 ? process.argv[iLevel + 1] : level);
  const errors = findings.filter((c) => c.level === 'error').length;

  if (!QUIET) {
    console.log(`fleet lint — ${stats.docs} docs, ${stats.rules} rules, ${state.mcpServers.length} MCP servers\n`);
  }
  for (const c of findings) {
    const line = `  ${c.level === 'error' ? '✗' : '⚠'} [${c.code}] ${c.target}\n      ${c.message}`;
    if (c.level === 'error') console.error(line);
    else if (!QUIET) console.log(line);
  }

  if (shouldScream(findings)) {
    // ⚠️ DELIBERATELY LOUD: the silence IS the bug we are hunting.
    console.error(`\n🚨 ${errors} error(s) — a doc that fails to arrive where it is owed, and nobody would see it.`);
    process.exitCode = 1;
    return;
  }
  if (!QUIET) console.log(findings.length ? `\n${findings.length} warning(s), 0 error` : '\n✅ healthy fleet');
}

lint();
