// ═══════════════════════════════════════════════════════════════════════
// http-mod-lane.test.js — THE MOD ROUTE: one WHOLE answer, and the frames fall silent
// ═══════════════════════════════════════════════════════════════════════
//
// 🔴 THE DEFECT THIS LANE CLOSES, MEASURED 2026-10-23. A settings hook is capped
//    at 10,000 characters per output, so the gate is wired as N frames — and
//    when several frames REFUSE one call, Claude Code keeps ONE refusal reason.
//    Over 1,576 refusals of the maintainer's history, not one carried two
//    chunks of the same document: an `enforce` document larger than a frame
//    reached the agent as its LAST chunk only, the rest recorded delivered.
//
// 🎯 THE TARGET, one binary line per cell:
//   ① a document larger than a frame comes back WHOLE in ONE mod answer;
//   ② a refusing document comes back WHOLE as ONE `deny`, refusal text included;
//   ③ once the mod answered, the frames of the SAME tool call serve NOTHING;
//   ④ a failing mod request marks nothing, so the frames deliver as before;
//   ⑤ beyond the mod's own measured capacity the rest is NOT lost: it comes
//      back on the next action, through the existing queue.
//
// ⚠️ DRIVES `handle()` DIRECTLY with the modules the daemon wires — copied from
//    `http-carryover.test.js`, the suite that already does so. The socket is
//    proven by `http-lane-differential.test.js`; the mod side by
//    `claude plugin test mods/ctxroute-gate`.
// ⚠️ `mode: once` ON PURPOSE: a `dumb` document would be re-decided by every
//    frame and reappear for a reason that has nothing to do with this lane.
// ═══════════════════════════════════════════════════════════════════════

import { test, beforeEach, afterEach } from 'vitest';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import os from 'node:os';
import { createRequire } from 'node:module';

const require_ = createRequire(import.meta.url);

const TMP = fs.mkdtempSync(path.join(os.tmpdir(), 'ctxroute-modlane-'));
const DOCS = path.join(TMP, 'docs');
const CONFIG = path.join(TMP, 'config.json');
const STATE = path.join(TMP, 'state');

// ⚠️ Built from a char code, never written as an escape (see http-carryover).
const NL = String.fromCharCode(10);

let previousEnv = {};

beforeEach(() => {
  previousEnv = {
    docs: process.env.CTXROUTE_FILEDOCS_DIR,
    state: process.env.CTXROUTE_STATE_DIR,
    config: process.env.CTXROUTE_CONFIG_PATH,
  };
  fs.rmSync(DOCS, { recursive: true, force: true });
  fs.rmSync(STATE, { recursive: true, force: true });
  fs.rmSync(CONFIG, { force: true });
  fs.mkdirSync(DOCS, { recursive: true });
  process.env.CTXROUTE_FILEDOCS_DIR = DOCS;
  process.env.CTXROUTE_STATE_DIR = STATE;
  process.env.CTXROUTE_CONFIG_PATH = CONFIG;
});

afterEach(() => {
  process.env.CTXROUTE_FILEDOCS_DIR = previousEnv.docs;
  process.env.CTXROUTE_STATE_DIR = previousEnv.state;
  process.env.CTXROUTE_CONFIG_PATH = previousEnv.config;
});

const NB_FRAMES = 8;
const SESSION = 'modlane-session';
const ALL_FRAMES = [1, 2, 3, 4, 5, 6, 7, 8];

function payload(invocationId) {
  return {
    hook_event_name: 'PreToolUse',
    tool_name: 'Bash',
    tool_input: { command: 'cat C:/proj/server.js' },
    session_id: SESSION,
    tool_use_id: invocationId,
  };
}

/** The mod's question: ONE request on the mod route. */
function askMod(handle, deps, invocationId) {
  // The URL `mod-endpoint.js` hands the Claude Code mod: the route, and the harness it declares.
  return handle(JSON.stringify(payload(invocationId)), '/mod?harness=claudeCode', deps);
}

/** The frames of the same tool call, as the wiring POSTs them. */
function runFrames(handle, deps, invocationId) {
  const got = [];
  for (const k of ALL_FRAMES) {
    const answer = handle(JSON.stringify(payload(invocationId)), `/pretool?frame=${k}&frames=${NB_FRAMES}`, deps);
    const h = answer && answer.hookSpecificOutput;
    const text = h && (h.additionalContext || h.permissionDecisionReason);
    if (text) got.push(text);
  }
  return got;
}

/** The engine and shells, wired exactly as the daemon wires them. */
function freshDeps() {
  const frameSequencer = require_('../src/frame-sequencer-pure.js');
  const carryover = require_('../src/carryover-pure.js');
  const { run } = require_('../src/pretool-core.js');
  const { output } = require_('../src/hooks/doc-inject.js');
  const parseFrames = require_('../src/lib-pure.js').parseFrameArgs;
  return {
    runFn: run,
    outputFn: output,
    parseFrames,
    store: null,
    frameSequencerState: frameSequencer.createState(),
    carryoverState: carryover.createState(),
  };
}

/** A `once` document of `count` distinct, individually checkable lines. */
function writeDoc(name, count, extraHead = [], mode = 'once') {
  const lines = Array.from({ length: count }, (_, i) => `${name} line ${i} — invariant to preserve`);
  const head = ['---', 'match: server.js', `mode: ${mode}`, ...extraHead, '---', `# ${name}`];
  fs.writeFileSync(path.join(DOCS, `${name}.md`), head.concat(lines).join(NL) + NL);
  return lines;
}

function missingFrom(text, lines) {
  const got = new Set(text.split(NL).map((l) => l.trim()));
  return lines.filter((l) => !got.has(l));
}

test('① a document LARGER THAN A FRAME comes back WHOLE in ONE mod answer', () => {
  // ~840 lines × ~37 c ≈ 31,000 c: four times a frame's 8,000, under the mod's 100,000 wall.
  const lines = writeDoc('big', 840);
  const { handle } = require_('../src/hooks/http-server.js');
  const answer = askMod(handle, freshDeps(), 't1-inv-1');
  assert.equal(typeof answer.context, 'string', 'the mod must receive the document as context');
  assert.ok(answer.context.length > 8000 * 3, `the answer must exceed what three frames carry, got ${answer.context.length}`);
  assert.deepEqual(missingFrom(answer.context, lines).slice(0, 3), [], 'every line must be in the ONE answer');
  assert.equal(answer.deny, undefined, 'an informative document never refuses');
  assert.equal(answer.hookSpecificOutput, undefined, 'the mod speaks its own dialect, never the hook envelope');
});

test('② a REFUSING document comes back WHOLE as ONE deny, refusal text included', () => {
  const lines = writeDoc('guard', 840, ['enforce: true']);
  const { handle } = require_('../src/hooks/http-server.js');
  const answer = askMod(handle, freshDeps(), 't2-inv-1');
  assert.equal(typeof answer.deny, 'string', 'an enforce document must refuse through the mod');
  assert.ok(answer.deny.startsWith('[ACTION REFUSED — read this, then start over]'), 'the refusal text is denyOutput\'s, byte for byte');
  assert.deepEqual(missingFrom(answer.deny, lines).slice(0, 3), [], 'every line of the refusing document is in the ONE refusal');
  assert.equal(answer.context, undefined, 'a refusal carries no separate context');
});

test('③ once the mod answered, the frames of the SAME tool call serve NOTHING', () => {
  // 🛑 `mode: dumb` HERE, AND ONLY HERE: a `once` document is already spent once
  //    the mod received it, so the frames would fall silent for THAT reason and
  //    this cell would stay green with the take-over removed (seen 2026-10-23).
  //    A `dumb` document is re-decided by every frame: only the take-over keeps
  //    it from going out a second time.
  writeDoc('big', 840, [], 'dumb');
  const { handle } = require_('../src/hooks/http-server.js');
  const deps = freshDeps();
  const answer = askMod(handle, deps, 't3-inv-1');
  assert.ok(answer.context, 'anti-vacuity: the mod must really have been served');
  assert.deepEqual(runFrames(handle, deps, 't3-inv-1'), [], 'a frame answering after the mod would deliver the document twice');
});

test('③bis a DIFFERENT tool call is untouched: its frames still serve', () => {
  writeDoc('big', 840);
  const { handle } = require_('../src/hooks/http-server.js');
  const deps = freshDeps();
  askMod(handle, deps, 't4-inv-1');
  // A dumb document so the second call has something to say for its own reason.
  fs.writeFileSync(path.join(DOCS, 'small.md'), ['---', 'match: server.js', 'mode: dumb', '---', '# small', 'small body'].join(NL) + NL);
  const texts = runFrames(handle, deps, 't4-inv-2');
  assert.ok(texts.join('').includes('small body'), 'taking one invocation over must never silence another');
});

test('④ a FAILING mod request marks nothing: the frames deliver as before', () => {
  const lines = writeDoc('big', 840);
  const { handle } = require_('../src/hooks/http-server.js');
  const deps = freshDeps();
  const boom = { ...deps, runFn: () => { throw new Error('mod request failed'); } };
  assert.deepEqual(askMod(handle, boom, 't5-inv-1'), {}, 'a failing request answers nothing (fail-open)');
  const texts = runFrames(handle, deps, 't5-inv-1');
  assert.deepEqual(missingFrom(texts.join(NL), lines).slice(0, 3), [],
    'the mod failed, so the frames must carry the whole document exactly as they always did');
});

test('④bis the route NAMES NO HARNESS: none or an unknown one is refused, marks nothing, the frames serve', () => {
  // 🛑 The capacity and identity are read from the DECLARED harness's profile. Guessing one
  //    when none (or an unknown one) is declared would serve a harness with numbers measured
  //    on another — the refusal is named in the journal and the frames keep the call.
  const lines = writeDoc('big', 840, [], 'dumb');
  const { handle } = require_('../src/hooks/http-server.js');
  const deps = freshDeps();
  for (const [url, inv] of [['/mod', 't7-inv-1'], ['/mod?harness=gemini', 't7-inv-2'], ['/mod?harness=toString', 't7-inv-3']]) {
    assert.deepEqual(handle(JSON.stringify(payload(inv)), url, deps), {}, `${url} must be refused with an empty answer`);
  }
  // Nothing was taken over: the frames of a refused call deliver the whole document.
  const texts = runFrames(handle, deps, 't7-inv-2');
  assert.deepEqual(missingFrom(texts.join(NL), lines).slice(0, 3), [],
    'a refused mod request must leave the call to the frames, whole');
});

test('⑤ beyond the mod\'s capacity the rest is NOT lost: it comes back on the next action', () => {
  // ~3,200 lines ≈ 120,000 c: more than the harness's 100,000 wall per answer.
  const lines = writeDoc('huge', 3200);
  // 🛑 A LITERAL, never read from the profile: it is Claude Code's wall (documented, measured
  //    2026-10-26), and a profile raised above it must turn this cell red, not move it along.
  const wall = 100000;
  const { handle } = require_('../src/hooks/http-server.js');
  const deps = freshDeps();
  const first = askMod(handle, deps, 't6-inv-1');
  // 🛑 NO SLACK: past the wall Claude Code hands the agent a preview and a file path (measured
  //    2026-10-26, 120,000 c spilled), so one character over is a document that did not arrive.
  assert.ok(first.context.length <= wall, `one mod answer must stay within the wall (${wall}), got ${first.context.length}`);
  const delivered = new Set(first.context.split(NL).map((l) => l.trim()));
  assert.ok(lines.some((l) => !delivered.has(l)), 'anti-vacuity: the first answer must really leave something behind');
  // One traversal per statement: the later answers first, then their lines.
  const later = ['t6-inv-2', 't6-inv-3', 't6-inv-4'].map((inv) => String(askMod(handle, deps, inv).context || ''));
  for (const l of later.join(NL).split(NL)) delivered.add(l.trim());
  const missing = lines.filter((l) => !delivered.has(l));
  assert.deepEqual(missing.slice(0, 3), [], `${missing.length} line(s) never came back — the queue must carry the rest`);
});
