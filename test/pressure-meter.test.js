// ═══════════════════════════════════════════════════════════════════════
// pressure-meter.test.js — the volume a context has received is counted WHOLE (2026-12-03)
// ═══════════════════════════════════════════════════════════════════════
// 🔑 WHY: `cost.share`, `gap` and `tiers` read "how much ctxroute delivered since the last
//    compaction". A reading that misses deliveries is LOW, and a low reading keeps a pressure
//    tier asleep while the context fills — the exact stall these words exist to prevent.
// ⚠️ IN-PROCESS on the real core (`pretool-core.run`), the lock-less path forced the way
//    `transport-conformance.test.js` forces it (a lock that refuses), and one REAL spawn of the
//    session shell, because only a spawn proves the shell reads and writes what it should.
// ═══════════════════════════════════════════════════════════════════════
import { test, beforeEach, afterAll } from 'vitest';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { execFile } from 'node:child_process';
import { createRequire } from 'node:module';

const require = createRequire(import.meta.url);

const TMP = fs.mkdtempSync(path.join(os.tmpdir(), 'ctxroute-pressure-meter-'));
const DOCS = path.join(TMP, 'docs');
const MCP_DOCS = path.join(TMP, 'mcpdocs');
const SESSION_DOCS = path.join(TMP, 'session');
const STATE = path.join(TMP, 'state');
const SKILLS = path.join(TMP, 'skills');
const CONFIG = path.join(TMP, 'config.json');
const ENV = {
  CTXROUTE_FILEDOCS_DIR: DOCS, CTXROUTE_DOCS_DIR: MCP_DOCS, CTXROUTE_SESSIONDOCS_DIR: SESSION_DOCS,
  CTXROUTE_STATE_DIR: STATE, CTXROUTE_CONFIG_PATH: CONFIG, CTXROUTE_SKILLS_DIR: SKILLS, CTXROUTE_LOCK_TIMEOUT_MS: '30',
};
let sid = 0;

beforeEach(() => {
  for (const d of [DOCS, MCP_DOCS, SESSION_DOCS, STATE, SKILLS]) {
    fs.rmSync(d, { recursive: true, force: true });
    fs.mkdirSync(d, { recursive: true });
  }
  fs.mkdirSync(path.join(MCP_DOCS, 'mcp'), { recursive: true });
  fs.writeFileSync(CONFIG, JSON.stringify({ enabled: true, showNotification: false }));
  Object.assign(process.env, ENV);
  sid += 1;
});

afterAll(() => {
  for (const k of Object.keys(ENV)) delete process.env[k];
  fs.rmSync(TMP, { recursive: true, force: true });
});

/** ⚠️ FRESH import: `paths.js` is lazy but the module cache is not. */
function engine() {
  for (const k of Object.keys(require.cache)) {
    if (/pretool-core|emission-core|paths|session-store|collect-core|corpus|lock|source-adapters|log/.test(k)) delete require.cache[k];
  }
  return { run: require('../src/pretool-core.js').run, lock: require('../src/lock.js'), lib: require('../src/lib-pure.js') };
}

const BODY = 'PLAIN_DOC ' + 'x'.repeat(190); // 200 characters, 201 with the body's own newline
const plain = () => fs.writeFileSync(path.join(DOCS, 'plain.md'), `---\nmatch: server.js\nmode: dumb\n---\n${BODY}\n`);
const watcher = () => fs.writeFileSync(path.join(DOCS, 'watch.md'), '---\ntool: ["*"]\ncost: {"gesture": 100000}\nmode: dumb\n---\nWATCHING\n');
const session = () => 'meter-' + sid;
const counted = (lib) => {
  const f = path.join(STATE, 'cost-' + lib.sanitizeSessionId(session()) + '.json');
  return fs.existsSync(f) ? JSON.parse(fs.readFileSync(f, 'utf8')).chars : null;
};
const journal = () => {
  const f = path.join(STATE, 'ctxroute-hooks.log');
  return fs.existsSync(f) ? fs.readFileSync(f, 'utf8') : '';
};

function action(run, opts, toolName = 'Read') {
  let text = null;
  run(
    { tool_name: toolName, tool_input: { file_path: 'C:/p/server.js' }, session_id: session() },
    (_d, f) => { text = f; },
    opts,
  );
  return text;
}

// ── ① THE LOCK-LESS PATH COUNTS WHAT IT DELIVERED, under the SAME lock taken again ──
test('METER ①: an action decided without the lock is still counted, under the doc lock taken again', () => {
  plain();
  watcher();
  const { run, lock, lib } = engine();
  let calls = 0;
  // The first acquisition is refused (contention), every later one is the real lock.
  const withLock = (dir, fn, o) => (++calls === 1 ? (o ? o.fallback : null) : lock.withLock(dir, fn, o));
  const text = action(run, { withLock });
  assert.match(String(text), /PLAIN_DOC/, 'the lock-less path still delivers');
  assert.equal(calls, 2, 'the counting retakes the lock exactly once');
  assert.equal(counted(lib), BODY.length + 1);
});

test('METER ①bis: a count that cannot take the lock either is a NAMED loss in the journal', () => {
  plain();
  watcher();
  const { run, lib } = engine();
  const withLock = (_dir, _fn, o) => (o ? o.fallback : null);
  action(run, { withLock });
  assert.equal(counted(lib), null);
  assert.match(journal(), /event=cost-lost chars=201 tool=Read/);
});

test('METER ①ter: with nothing watching, the lock-less path neither counts nor journals', () => {
  plain();
  const { run, lib } = engine();
  const withLock = (_dir, _fn, o) => (o ? o.fallback : null);
  action(run, { withLock });
  assert.equal(counted(lib), null);
  assert.doesNotMatch(journal(), /cost-lost/);
});

// ── ② WHO DECLARES A VOLUME WORD IS SEEN WHEREVER IT LIVES (point ⑤ of § O) ──
test('METER ②: a SKILL entry declaring `cost` arms the count even on an action it does not match', () => {
  plain();
  fs.writeFileSync(CONFIG, JSON.stringify({ enabled: true, showNotification: false, skills: { s: { match: 'nowhere-xyz', cost: { session: 1 } } } }));
  const { run, lib } = engine();
  action(run);
  assert.equal(counted(lib), BODY.length + 1);
});

test('METER ②bis: an MCP doc declaring `cost` arms the count on a NON-MCP action', () => {
  plain();
  fs.writeFileSync(path.join(MCP_DOCS, 'mcp', 'srv.md'), '---\ncost: {"session": 1}\n---\nMCP_WATCH\n');
  const { run, lib } = engine();
  action(run);
  assert.equal(counted(lib), BODY.length + 1);
});

test('METER ②ter: control — an MCP doc WITHOUT a volume word arms nothing', () => {
  plain();
  fs.writeFileSync(path.join(MCP_DOCS, 'mcp', 'srv.md'), '---\nmode: dumb\n---\nMCP_PLAIN\n');
  const { run, lib } = engine();
  action(run);
  assert.equal(counted(lib), null);
});

// ── ③ THE DOCS DELIVERED WHEN A CONTEXT STARTS ARE PART OF ITS VOLUME ──
function sessionStart() {
  const payload = { session_id: session(), hook_event_name: 'SessionStart', source: 'compact' };
  return new Promise((resolve) => {
    const child = execFile(process.execPath, [path.join(__dirname, '..', 'src', 'hooks', 'session-inject.js')], {
      encoding: 'utf8', env: { ...process.env, ...ENV },
    }, (_err, stdout) => resolve(stdout));
    child.stdin.end(JSON.stringify(payload));
  });
}

test('METER ③: the session docs delivered at start are counted when a volume word is declared', async () => {
  watcher();
  const sessionBody = 'SESSION_DOC ' + 'y'.repeat(88);
  fs.writeFileSync(path.join(SESSION_DOCS, 'start.md'), sessionBody + '\n');
  const out = await sessionStart();
  assert.match(out, /SESSION_DOC/);
  const { lib } = engine();
  assert.equal(counted(lib), sessionBody.length);
});

test('METER ③bis: control — with no volume word declared, the session shell writes no count', async () => {
  fs.writeFileSync(path.join(SESSION_DOCS, 'start.md'), 'SESSION_DOC\n');
  const out = await sessionStart();
  assert.match(out, /SESSION_DOC/);
  const { lib } = engine();
  assert.equal(counted(lib), null);
});

// ── ④ THE DENOMINATOR: the window is recorded once the context counts its volume ──
// 🔑 The sensor's observation (`wrap-up-observe`) was written only when `wrapUp` was on; a share
//    can only be read against the compaction window, so a context whose volume is counted must
//    keep its window too. The arming fact is the context's own `cost-` record.
function observe(data, config) {
  for (const k of Object.keys(require.cache)) {
    if (/wrap-up-observe|paths|session-store|store-resolve|lock|log/.test(k)) delete require.cache[k];
  }
  return require('../src/hooks/wrap-up-observe.js').record(data, config);
}
const sensor = () => ({ session_id: session(), context: { tokens: 1000, window: 200000, percent: 0 } });

test('METER ④: with `wrapUp` off, the window is recorded when the context counts its volume', () => {
  const { lib } = engine();
  fs.writeFileSync(path.join(STATE, 'cost-' + lib.sanitizeSessionId(session()) + '.json'), JSON.stringify({ chars: 5 }));
  assert.equal(observe(sensor(), {}), true);
  const rec = JSON.parse(fs.readFileSync(path.join(STATE, 'wrap-up-' + lib.sanitizeSessionId(session()) + '.json'), 'utf8'));
  assert.deepEqual(rec.observation, { tokens: 1000, window: 200000, percent: 0 });
});

test('METER ④bis: control — with `wrapUp` off and no count, nothing is recorded', () => {
  const { lib } = engine();
  assert.equal(observe(sensor(), {}), false);
  assert.equal(fs.existsSync(path.join(STATE, 'wrap-up-' + lib.sanitizeSessionId(session()) + '.json')), false);
});

// ── ⑤ `cost.share` THROUGH THE REAL SHELL: the window the sensor recorded × the harness ratio ──
// ⚠️ A REAL SPAWN of `doc-inject.js`: the ratio is handed by the SHELL (`CHARS_PER_TOKEN.claudeCode`),
//    so only the shell proves it is handed at all. Window 1,000 tokens × 2.07 = 2,070 c; the plain
//    doc delivers 201 c = 9.7 % of it.
function preTool() {
  const payload = { session_id: session(), cwd: 'C:/p', hook_event_name: 'PreToolUse', tool_name: 'Read', tool_input: { file_path: 'C:/p/server.js' }, tool_use_id: 'u' + sid };
  return new Promise((resolve) => {
    const child = execFile(process.execPath, [path.join(__dirname, '..', 'src', 'hooks', 'doc-inject.js')], {
      encoding: 'utf8', env: { ...process.env, ...ENV },
    }, (_err, stdout) => resolve(stdout.trim() === '' ? '' : JSON.parse(stdout).hookSpecificOutput.additionalContext));
    child.stdin.end(JSON.stringify(payload));
  });
}
const shareWatcher = (level) => fs.writeFileSync(path.join(DOCS, 'share.md'), `---\ntool: ["*"]\ncost: {"share": "${level}"}\nmode: dumb\n---\nSHARE_WATCH\n`);
const windowObserved = (lib, tokens) => fs.writeFileSync(path.join(STATE, 'wrap-up-' + lib.sanitizeSessionId(session()) + '.json'), JSON.stringify({ observation: { tokens: 1, window: tokens, percent: 0 } }));

test('METER ⑤: `cost.share` wakes above its share of the observed window, with the share in the reading', async () => {
  plain();
  shareWatcher('5%');
  windowObserved(engine().lib, 1000);
  const out = await preTool();
  assert.match(out, /SHARE_WATCH\n\[cost: this action 201 c, since the last compaction 201 c \(9% of the compaction window\), heaviest: /);
});

// ⚠️ THE REAL CHAIN of `gap` (2026-12-03): three real spawns. `plain` (201 c) feeds the volume, `gapped`
//    (a `dumb` doc!) waits 300 c between deliveries: delivered (first time, never held), held (208 c
//    received since), delivered again (409 c). Seen red with `gapMet` forced to true.
test('METER ⑥: `gap` spaces out the RE-deliveries of a doc, through the real shell', async () => {
  plain();
  fs.writeFileSync(path.join(DOCS, 'gapped.md'), '---\nmatch: server.js\nmode: dumb\ngap: {"chars": 300}\n---\nGAPPED\n');
  const seen = [];
  for (let i = 0; i < 3; i++) seen.push(/GAPPED/.test(await preTool()));
  assert.deepStrictEqual(seen, [true, false, true]);
});

// ⚠️ THE REAL CHAIN of `tiers` (2026-12-03): window 1,000 tokens × 2.07 = 2,070 c. `tiered` is `dumb`
//    until the context holds 15 %, then `once`. Before action 3 the context holds ~2 × 208 c = 20 %:
//    the tier speaks, and the doc, already seen (a doc with tiers keeps its memory even in `dumb`),
//    stays silent. Seen red with the tier ignored.
test('METER ⑦: a tier switches a doc to `once` once the context holds its share, through the real shell', async () => {
  plain();
  fs.writeFileSync(path.join(DOCS, 'tiered.md'), '---\nmatch: server.js\nmode: dumb\ntiers: [{"share": "15%", "mode": "once"}]\n---\nTIERED\n');
  windowObserved(engine().lib, 1000);
  const seen = [];
  for (let i = 0; i < 3; i++) seen.push(/TIERED/.test(await preTool()));
  assert.deepStrictEqual(seen, [true, true, false]);
});

test('METER ⑦bis: entering a tier is journaled ONCE per doc and per regime, through the real shell', async () => {
  plain();
  fs.writeFileSync(path.join(DOCS, 'crossing.md'), '---\nmatch: server.js\nmode: dumb\ntiers: [{"share": "15%", "mode": "dumb"}]\n---\nTIERED\n');
  windowObserved(engine().lib, 1000);
  for (let i = 0; i < 5; i++) await preTool();
  const lines = journal().match(/event=tier-crossed doc=\S*crossing\.md tier=15% session=\d+ tool=Read/g) || [];
  assert.strictEqual(lines.length, 1, journal());
});

// ⚠️ THE REAL CHAIN of `enforce: "lock"` (2026-12-03): the lock doc watches every tool but excludes
//    the docs folder (the way out). Below 15 % it is an ordinary `once` doc; above, EVERY gesture it
//    bites is refused with its body, twice in a row (no alternation), while repairing a doc passes.
function decisionOn(filePath) {
  const payload = { session_id: session(), cwd: 'C:/p', hook_event_name: 'PreToolUse', tool_name: 'Read', tool_input: { file_path: filePath }, tool_use_id: 'u' + sid + filePath };
  return new Promise((resolve) => {
    const child = execFile(process.execPath, [path.join(__dirname, '..', 'src', 'hooks', 'doc-inject.js')], {
      encoding: 'utf8', env: { ...process.env, ...ENV },
    }, (_err, stdout) => {
      const out = stdout.trim() === '' ? {} : JSON.parse(stdout).hookSpecificOutput || {};
      resolve(out.permissionDecision === 'deny' && /LOCKED/.test(out.permissionDecisionReason) ? 'locked' : 'free');
    });
    child.stdin.end(JSON.stringify(payload));
  });
}
test('METER ⑧: the lock tier refuses every gesture it bites, with no alternation, and lets the repair through', async () => {
  plain();
  fs.writeFileSync(path.join(DOCS, 'lock.md'), '---\ntool: ["*"]\nexclude: ["/docs/"]\nmode: once\ntiers: [{"share": "15%", "enforce": "lock"}]\n---\nLOCKED\n');
  windowObserved(engine().lib, 1000);
  const seen = [];
  for (const file of ['C:/p/server.js', 'C:/p/server.js', 'C:/p/server.js', 'C:/p/server.js', 'C:/p/docs/fix.md']) seen.push(await decisionOn(file));
  assert.deepStrictEqual(seen, ['free', 'free', 'locked', 'locked', 'free']);
});

test('METER ⑤bis: below its share, and with NO observed window, a share level stays asleep', async () => {
  plain();
  shareWatcher('50%');
  windowObserved(engine().lib, 1000);
  assert.doesNotMatch(await preTool(), /SHARE_WATCH/);
  fs.rmSync(STATE, { recursive: true, force: true });
  fs.mkdirSync(STATE, { recursive: true });
  shareWatcher('1%');
  const out = await preTool();
  assert.match(out, /PLAIN_DOC/);
  assert.doesNotMatch(out, /SHARE_WATCH/, 'an unknown window crosses nothing');
});
