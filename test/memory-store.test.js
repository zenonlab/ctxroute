// ═══════════════════════════════════════════════════════════════════════
// memory-store.js — the state of a LIVING daemon.
// ═══════════════════════════════════════════════════════════════════════
//
// 🔑 WHAT THESE CELLS ARE REALLY PROVING. Not "a Map works". The disk store had
//    to simulate serialisation by hand (lock, tmp+rename, lock-less fallback,
//    bounded retries) and produced three flaky bugs doing it. This module drops
//    all of that because the KERNEL already serialises the daemon's callers. So
//    what has to be proven here is exactly what remains OURS: the API is the
//    same, the ceiling is real, the save survives a crash, and the restore is
//    fail-open.
// ⚠️ CONCURRENCY IS NOT TESTED HERE, and that is deliberate: there is none to
//    test. It is proven where it exists — at the socket, in
//    `state-daemon.test.js`, with real processes.
// ═══════════════════════════════════════════════════════════════════════

import { test, afterAll } from 'vitest';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { createRequire } from 'node:module';
// 🛑 STATIC, DIRECT IMPORT OF THE MUTATED MODULE. Stryker's `perTest` coverage
//    maps a mutant to the tests that covered it, and a dynamic `require` breaks
//    that mapping: MEASURED 2026-08-20, `memory-store-pure.js` scored **0.00 %,
//    45 survivors out of 45** — the decisions were covered THROUGH the I/O shell,
//    so Stryker saw no test at all. The rule was already written; it was broken
//    here. Reaching the pure module directly is what makes the score real.
import {
  key, evict, touch, adopt, purge, isEphemeral, isWriteThrough, persistTick, shouldFlush,
  createState, set as poser, keys as clefs, size as taille,
  MAX_SCOPES, MAX_EPHEMERAL, PERSIST_EVERY, stateStores,
  MAX_EPHEMERAL_BYTES, weightOf,
} from '../src/memory-store-pure.js';

// ═══ THE STATE-STORE REGISTRY IS A CONTRACT (23/09/2026) ═══
// ⚠️ Written HARD-CODED on purpose (a test never derives its expectation from what it checks):
//    this table decides which lock guards a store, whether compaction purges it and whether
//    eviction may age it out. Changing a line here is changing that contract, knowingly.
test('stateStores: every per-scope store, its lock class and its lifetime', () => {
  assert.deepEqual(stateStores(), [
    { prefix: 'doc-seen-', lock: 'doc', durable: true },
    { prefix: 'ctxroute-seen-', lock: 'doc', durable: true },
    { prefix: 'turn-count-', lock: 'turn', durable: true },
    { prefix: 'plan-', lock: 'doc', durable: false },
    { prefix: 'remainder-', lock: 'doc', durable: true },
    { prefix: 'category-', lock: 'doc', durable: true },
    { prefix: 'wrap-up-', lock: 'turn', durable: true },
    { prefix: 'touched-', lock: 'turn', durable: true },
    { prefix: 'cost-', lock: 'doc', durable: true },
  ]);
});

// ⚠️ A HELPER, NOT A TWIN: the pure state is TWO maps (one LRU per lifetime)
//    since 2026-08-21, so a cell can no longer hand it a bare `Map`. Building it
//    through `createState`/`set` means the cells exercise the REAL routing —
//    a literal `{durable, ephemere}` here would let a key land in the wrong
//    class without anything noticing.
const stateOf = (pairs) => {
  const e = createState();
  for (const [k, v] of pairs) poser(e, k, v);
  return e;
};

const require = createRequire(import.meta.url);
// ⚠️ The I/O shell is loaded dynamically (it reads env-driven paths at require
//    time) and is NOT mutated — that is fine.
const { createMemoryStore } = require('../src/memory-store.js');

const TMP = fs.mkdtempSync(path.join(os.tmpdir(), 'ctxroute-mem-'));
afterAll(() => fs.rmSync(TMP, { recursive: true, force: true }));

// ⚠️ A STORE WITH A PATH REGISTERS A `process.on('exit')` HOOK — that is the
//    CLEAN-EXIT authority, and it is right. But a suite builds a dozen stores in
//    one process, so every cell that is NOT about the exit path injects a no-op
//    registrar: piling listeners onto a long-lived emitter is the accumulation
//    class this repo audits everywhere else, and it would surface as a warning
//    nobody reads rather than as a red.
const WITHOUT_OUTPUT = { onExit: () => () => {} };
const freshEntry = (itemName) => createMemoryStore({ snapshotPath: path.join(TMP, itemName, 'snapshot.json'), ...WITHOUT_OUTPUT });

// ── ① THE API IS THE SAME, OR NOTHING CAN BE SWAPPED ────────────────────
// ⚠️ The whole migration rests on this: `pretool-core` and `emission-core` call
//    `loadState`/`saveState` and must not know which of the two they hold.
test('SAME CONTRACT as the disk store: absent = {}, written = read back identically', () => {
  const s = freshEntry('contrat');
  assert.deepEqual(s.loadState('doc-seen-', 'jamais-vu'), {},
    'an absent scope must answer {} — the fail-open the whole engine relies on');
  const state = { 'docs/a.md': { seen: true, sinceLastCall: 3 } };
  s.saveState('doc-seen-', 'sess', state);
  assert.deepEqual(s.loadState('doc-seen-', 'sess'), state);
});

// ⚠️ PREFIXES MUST NOT MIX: three stores share one memory (`doc-seen-`, `plan-`,
//    `remainder-`). If the key were the session alone, a plan would overwrite a
//    cadence state — silently.
test('PREFIXES ARE ISOLATED: the same session id in two stores does not collide', () => {
  const s = freshEntry('prefixes');
  s.saveState('doc-seen-', 'x', { a: 1 });
  s.saveState('plan-', 'x', { b: 2 });
  assert.deepEqual(s.loadState('doc-seen-', 'x'), { a: 1 });
  assert.deepEqual(s.loadState('plan-', 'x'), { b: 2 });
});

// ⚠️ A session id is ARBITRARY TEXT coming from a harness. On a plain object,
//    `__proto__` is not a key — it is an assignment to the prototype, and the
//    read that follows returns something nobody stored.
test('A HOSTILE KEY IS DATA, never a prototype', () => {
  const s = freshEntry('proto');
  s.saveState('doc-seen-', '__proto__', { polluted: true });
  assert.deepEqual(s.loadState('doc-seen-', 'autre'), {},
    'another scope must stay empty — a Map cannot be polluted through a prototype');
  assert.deepEqual(s.loadState('doc-seen-', '__proto__'), { polluted: true });
});

// ── ② THE CEILING IS REAL — the space doctrine, applied to RAM ──────────
// 🛑 A daemon runs for weeks and nothing in a payload ever says "this session is
//    over". Without a bound this Map grows monotonically: that is not "a big
//    number", it is a DATED outage.
// ⚠️ The bound is a COUNT, never a deduction about death: we keep the N most
//    recently used and drop the coldest. No clock, no liveness probe.
test('CEILING: the memory is bounded, and it is the COLDEST scope that goes', () => {
  // 🛑 NO SNAPSHOT HERE, AND IT IS A MEASUREMENT, NOT A CONVENIENCE. The CEILING
  //    is a property of the MEMORY; the snapshot has its own cells (⑧ below).
  // ⚠️ Until 2026-08-21 the store rewrote its WHOLE snapshot on EVERY state
  //    write, so filling it to the ceiling cost O(entries) of disk per write and
  //    timed this cell out at 4096 — that TIMEOUT is how the defect was found.
  //    It is closed (count + clean exit), and this cell still asks for no
  //    snapshot: what it proves has nothing to do with the disk.
  const s = createMemoryStore({ snapshotPath: null });
  for (let i = 0; i < MAX_SCOPES + 50; i += 1) s.saveState('doc-seen-', 'sess-' + i, { i });

  assert.equal(s.size(), MAX_SCOPES,
    `the memory must be capped at ${MAX_SCOPES} scopes, measured ${s.size()} — an unbounded writer is an outage with a date`);
  assert.deepEqual(s.loadState('doc-seen-', 'sess-0'), {}, 'the oldest scope must have been evicted');
  assert.deepEqual(s.loadState('doc-seen-', 'sess-' + (MAX_SCOPES + 49)), { i: MAX_SCOPES + 49 },
    'the newest scope must still be there');
});

test('LRU: READING a scope protects it from the next eviction', () => {
  // 🛑 NO SNAPSHOT, same reason as the ceiling cell above: what is under test
  //    here is the LRU, which lives entirely in memory.
  const s = createMemoryStore({ snapshotPath: null });
  for (let i = 0; i < MAX_SCOPES; i += 1) s.saveState('doc-seen-', 'sess-' + i, { i });
  // `sess-0` is the coldest… until it is read.
  assert.deepEqual(s.loadState('doc-seen-', 'sess-0'), { i: 0 });
  s.saveState('doc-seen-', 'nouveau', { freshEntry: true });

  assert.deepEqual(s.loadState('doc-seen-', 'sess-0'), { i: 0 },
    'a scope just read must survive: reading IS a use, otherwise the busiest session gets evicted');
  assert.deepEqual(s.loadState('doc-seen-', 'sess-1'), {}, 'the new coldest one is the one that goes');
});

// ── ③ PURGE IS AN ORDER RECEIVED, never a deduction ─────────────────────
// ⚠️ A compaction empties the real context, so what was injected before it no
//    longer describes anything. The harness SAYS it (PreCompact); we never
//    infer it.
test('PURGE BY PREFIX: a compaction empties that session and touches no other', () => {
  const s = freshEntry('purge');
  s.saveState('doc-seen-', 'sess-a', { a: 1 });
  s.saveState('plan-', 'sess-a', { p: 1 });
  s.saveState('doc-seen-', 'sess-b', { b: 1 });

  assert.equal(s.purge('doc-seen-sess-a'), 1, 'exactly one entry matches that prefix');
  assert.deepEqual(s.loadState('doc-seen-', 'sess-a'), {});
  assert.deepEqual(s.loadState('plan-', 'sess-a'), { p: 1 }, 'another store of the same session is untouched');
  assert.deepEqual(s.loadState('doc-seen-', 'sess-b'), { b: 1 }, 'another session is untouched');
});

// ── ④ THE DISK IS A SAVE, AND IT SURVIVES A CRASH ───────────────────────
// 🛑 THE WRITE STAYS ATOMIC AND ITS REASON CHANGED. It no longer protects a
//    concurrent reader — there is none. It protects against a machine dying
//    mid-write: a corrupt save is worse than no save.
// 🔴 AND THE PROPERTY THIS CELL PROVES WAS RESTATED ON 2026-08-21. It used to be
//    "the state survives a restart", because every mutation wrote the whole
//    snapshot — O(total state) of disk per tool call. It is now "the state
//    survives a CLEAN restart entirely": the daemon's exit flushes what the count
//    had not. Hence the explicit `flush()` below — it is the SECOND authority,
//    fired here by hand exactly as `process.on('exit')` fires it in production.
test('SNAPSHOT: what a daemon knew, the next daemon finds again', () => {
  const filePath = path.join(TMP, 'reprise', 'snapshot.json');
  const a = createMemoryStore({ snapshotPath: filePath, ...WITHOUT_OUTPUT });
  a.saveState('doc-seen-', 'sess', { 'docs/x.md': { seen: true } });
  assert.equal(a.flush(), true, 'a clean exit must write what the count had not yet flushed');

  const b = createMemoryStore({ snapshotPath: filePath, ...WITHOUT_OUTPUT });
  assert.equal(b.restore(), 1, 'the new daemon must restore exactly what the previous one held');
  assert.deepEqual(b.loadState('doc-seen-', 'sess'), { 'docs/x.md': { seen: true } },
    'without this, every daemon restart re-delivers every `once` — the flaky we just closed, through a new door');
});

// ═══════════════════════════════════════════════════════════════════════
// 🔴 THE MEMOISED PLAN SURVIVES A CLEAN RESTART — AND NOTHING PROVED IT
// ═══════════════════════════════════════════════════════════════════════
// 🔴 WRITTEN 2026-09-20 AFTER A CHANGE THAT REMOVED EXACTLY THIS AND SHIPPED
//    GREEN. The snapshot was made to carry the DURABLE class only, on the
//    reasoning that a plan costs "a recomputation and never a re-delivery" —
//    a sentence quoted from a doc that had gone stale. The whole suite passed:
//    **2,798 tests, zero red**, because no cell drove "restart mid-action, then
//    a late frame". The operator caught it by asking the right question.
// 🔑 WHY IT MATTERS, AND IT IS THE PAIR THAT MATTERS, NEVER EITHER HALF:
//    `invocation-snapshot-pure.js` restores the ARRIVAL ORDER across a clean
//    death, so the daemon comes back knowing "this frame serves chunk 7". The
//    plan is the CONTENT that order points into. Keep the order and drop the
//    content and the daemon knows which chunk to serve and no longer has it —
//    the late frames of an invocation in flight then deliver NOTHING, silently,
//    exactly the kind of failure this project refuses.
// 🛑 SO THE TWO SNAPSHOTS ARE ONE GUARANTEE IN TWO FILES: `daemon-invocations.json`
//    holds the order, the store snapshot holds the plan. **IF you change what
//    either one carries, you MUST ask what the other one still points at.**
// ⚠️ This says nothing about the COST, which is real and measured: the live
//    production snapshot reached 35.46 MB of which 96 % was this class, rewritten
//    whole and synchronously in 183 ms. Making it cheaper is legitimate; making
//    it DISAPPEAR is what this cell forbids.
test('SNAPSHOT: the memoised plan SURVIVES a clean restart — the arrival order points into it', () => {
  const filePath = path.join(TMP, 'plan-survit', 'snapshot.json');
  const a = createMemoryStore({ snapshotPath: filePath, ...WITHOUT_OUTPUT });
  a.saveState('plan-', 'inv-7', { segments: ['chunk-one', 'chunk-seven'] });
  assert.equal(a.flush(), true, 'a clean exit must write what the count had not yet flushed');

  const b = createMemoryStore({ snapshotPath: filePath, ...WITHOUT_OUTPUT });
  assert.equal(b.restore(), 1, 'the new daemon restored nothing at all');
  assert.deepEqual(b.loadState('plan-', 'inv-7'), { segments: ['chunk-one', 'chunk-seven'] },
    'the plan did NOT survive the restart: the restored arrival order now names a chunk whose '
    + 'content is gone, so every late frame of an invocation in flight delivers NOTHING — silently');
});

// ⚠️ ANTI-VACUITY: the temporary file must really disappear, otherwise the
//    state directory fills with orphans nobody watches.
test('SNAPSHOT: no temporary file survives the write', () => {
  const folder = path.join(TMP, 'restes');
  const s = createMemoryStore({ snapshotPath: path.join(folder, 'snapshot.json'), ...WITHOUT_OUTPUT });
  // ⚠️ ENOUGH MUTATIONS TO CROSS THE COUNT SEVERAL TIMES, plus a flush: this cell
  //    must exercise REAL writes, and since 2026-08-21 twenty mutations no longer
  //    guarantee a single one. A cell that stopped writing would still be green
  //    on "no .tmp survives" — and green while measuring nothing.
  for (let i = 0; i < PERSIST_EVERY * 3; i += 1) s.saveState('doc-seen-', 'sess', { i });
  s.flush();
  assert.ok(fs.existsSync(path.join(folder, 'snapshot.json')), 'anti-vacuity: something must really have been written');
  assert.deepEqual(fs.readdirSync(folder).filter((f) => f.endsWith('.tmp')), [],
    'an abandoned .tmp piles up unseen');
});

// 🛑 FAIL-OPEN, IDENTICAL TO THE DISK STORE: a corrupt save costs ONE extra
//    delivery, never a broken action. A daemon that refuses to start because a
//    scratch file is malformed would take the whole fleet's injection down.
test('FAIL-OPEN: a CORRUPT snapshot yields an empty state, never an exception', () => {
  const filePath = path.join(TMP, 'corrompu', 'snapshot.json');
  fs.mkdirSync(path.dirname(filePath), { recursive: true });
  fs.writeFileSync(filePath, '{ this is not json');
  const s = createMemoryStore({ snapshotPath: filePath, ...WITHOUT_OUTPUT });
  assert.equal(s.restore(), 0);
  assert.deepEqual(s.loadState('doc-seen-', 'sess'), {});
});

test('FAIL-OPEN: an ABSENT snapshot is a normal start, not a failure', () => {
  const s = createMemoryStore({ snapshotPath: path.join(TMP, 'jamais', 'snapshot.json'), ...WITHOUT_OUTPUT });
  assert.equal(s.restore(), 0);
});

// ⚠️ A snapshot whose SHAPE is wrong (an object where an array is expected, a
//    malformed pair) must not poison the memory either. `JSON.parse` succeeds
//    there — so parsing is not the guardrail, the shape check is.
test('FAIL-OPEN: a snapshot with the wrong SHAPE poisons nothing', () => {
  const filePath = path.join(TMP, 'forme', 'snapshot.json');
  fs.mkdirSync(path.dirname(filePath), { recursive: true });
  fs.writeFileSync(filePath, JSON.stringify({ pas: 'un tableau' }));
  assert.equal(createMemoryStore({ snapshotPath: filePath, ...WITHOUT_OUTPUT }).restore(), 0);

  fs.writeFileSync(filePath, JSON.stringify([['bonne-cle', { ok: 1 }], ['seule'], [42, {}], ['nul', null]]));
  const s = createMemoryStore({ snapshotPath: filePath, ...WITHOUT_OUTPUT });
  assert.equal(s.restore(), 1, 'only the well-formed pair enters');
  assert.deepEqual(s.scopes(), ['bonne-cle']);
});

// ⚠️ WITHOUT a snapshot path the store is PURELY volatile — the shape used by
//    tests and by any caller that does not want a trace on disk. It must not
//    write anything anywhere.
test('NO PATH = no disk at all', () => {
  const s = createMemoryStore({});
  s.saveState('doc-seen-', 'sess', { a: 1 });
  assert.deepEqual(s.loadState('doc-seen-', 'sess'), { a: 1 });
  assert.equal(s.restore(), 0);
});

// ═══════════════════════════════════════════════════════════════════════
// THE DECISIONS, REACHED DIRECTLY — this is what Stryker actually measures.
// ⚠️ Going through the I/O shell covers the same lines but maps to NO mutant.
// ═══════════════════════════════════════════════════════════════════════

test('KEY: the prefix is part of the identity, never a suffix nobody reads', () => {
  assert.equal(key('doc-seen-', 'sess'), 'doc-seen-sess');
  assert.notEqual(key('doc-seen-', 'a'), key('plan-', 'a'), 'two stores of one session must not collide');
});

test('EVICT: drops the OLDEST first, and only above the ceiling', () => {
  const m = stateOf([['a', 1], ['b', 2], ['c', 3]]);
  assert.equal(evict(m, 3), 0, 'at the ceiling nothing is dropped');
  assert.equal(evict(m, 2), 1, 'one over the ceiling drops exactly one');
  assert.deepEqual(clefs(m), ['b', 'c'], 'the COLDEST goes — insertion order is the LRU');
  assert.equal(evict(m, 0), 2, 'a ceiling of zero empties it');
});

test('TOUCH: reading is a USE, and an absent key stays absent', () => {
  const m = stateOf([['a', { v: 1 }], ['b', { v: 2 }]]);
  assert.deepEqual(touch(m, 'a'), { v: 1 });
  assert.deepEqual(clefs(m), ['b', 'a'], 'the read entry moves to the young end');
  assert.equal(touch(m, 'absent'), undefined, 'an absent key must not be created by reading it');
  assert.equal(clefs(m).includes('absent'), false);
});

test('ADOPT: only well-formed pairs enter, and the ceiling applies', () => {
  const m = createState();
  assert.equal(adopt('pas un tableau', m, 10), 0);
  assert.equal(adopt({ x: 1 }, m, 10), 0, 'valid JSON of the wrong SHAPE is refused — parsing is not the guardrail');
  assert.equal(adopt([['a', { v: 1 }], ['seule'], [42, {}], ['nul', null], ['tab', []]], m, 10), 1,
    'a malformed pair, a non-string key, a null and an ARRAY value are all dropped');
  assert.deepEqual(clefs(m), ['a']);

  // 🔴 THE TWO CASES THE SHAPE GUARD REALLY EXISTS FOR — and without them FOUR
  //    mutants survived on that single line (measured in CI: `if (false)`,
  //    `&&` for `||`, `|| false`…). They all said the same thing: the cell
  //    exercised the guard without DISTINGUISHING what it does.
  //    · a NON-ARRAY entry: destructuring a number THROWS, so dropping the
  //      `Array.isArray` half turns a corrupt save into a crash at startup —
  //      the daemon would refuse to start over a scratch file.
  //    · an entry of THREE items: without the length half it is silently
  //      accepted, keeping its first two elements. A save we never wrote would
  //      become state we trust.
  // 🔴 ET LA VALEUR PRIMITIVE — dernier survivant du fichier, mesuré en CI.
  //    `!v` écarte null/undefined/0/''/false, `Array.isArray` écarte les tableaux,
  //    mais une CHAÎNE ou un NOMBRE non nuls passeraient sans `typeof v !== 'object'`.
  //    Un scope dont l'état serait la chaîne "seen" entrerait alors en mémoire, et
  //    le premier `Object.keys()` dessus rendrait ses INDICES de caractères — un
  //    état fantôme, silencieux. Ce garde n'est donc PAS redondant, et c'est le
  //    test qui ne le distinguait pas.
  const primitives = createState();
  assert.equal(adopt([['chaine', 'seen'], ['nombre', 42], ['bool', true], ['ok', { v: 1 }]], primitives, 10), 1,
    'a non-null PRIMITIVE is not a state: it must be dropped, never stored');
  assert.deepEqual(clefs(primitives), ['ok']);

  const hostile = createState();
  assert.equal(adopt([42, 'texte', null, ['a', { v: 1 }, 'surplus'], ['bon', { v: 2 }]], hostile, 10), 1,
    'a non-array entry must be DROPPED, never destructured (it would throw), and a 3-item entry is not a pair');
  assert.deepEqual(clefs(hostile), ['bon']);

  const grand = createState();
  assert.equal(adopt([['a', {}], ['b', {}], ['c', {}]], grand, 2), 2, 'the ceiling applies to a restore too');
  assert.deepEqual(clefs(grand), ['b', 'c']);
});

test('PURGE: by PREFIX, and it counts what it really removed', () => {
  const m = stateOf([['doc-seen-a', {}], ['doc-seen-ab', {}], ['plan-a', {}], ['doc-seen-b', {}]]);
  assert.equal(purge(m, 'doc-seen-a'), 2, 'the prefix matches `a` and `ab` — and says so');
  assert.deepEqual(clefs(m), ['doc-seen-b', 'plan-a'],
    'a purge sweeps BOTH classes, and the durable map is listed first — forgetting one map is the '
    + 'silent half of a purge');
  assert.equal(purge(m, 'rien-de-tel'), 0, 'a prefix matching nothing removes nothing and reports zero');
});

test('THE CEILING IS A REAL NUMBER, not an idea', () => {
  assert.equal(typeof MAX_SCOPES, 'number');
  assert.ok(MAX_SCOPES > 0, 'a ceiling of zero would evict everything on every write');
});

// ═══════════════════════════════════════════════════════════════════════
// ⑦ TWO CLASSES OF KEY, TWO BUDGETS (2026-08-21)
// ═══════════════════════════════════════════════════════════════════════
//
// 🔴 THE DEFECT THESE CELLS FORBID IS A SCALING ONE, AND IT IS SILENT. A `plan-`
//    key is born at EVERY tool call and dies with its action; a `doc-seen-` key
//    lives as long as its agent. Under ONE shared ceiling the ephemeral flood
//    evicts the durable — a single busy agent erases every other agent's memory
//    in a few hundred calls, and each eviction re-delivers a `once`. Nothing
//    errors, and it gets WORSE with the number of agents, i.e. exactly where the
//    product is aimed.
// ⚠️ The ceilings are passed as ARGUMENTS here: the cells must exercise the RULE,
//    never the production figures. Asserting on 4096 would make the test a copy
//    of the constant and turn any resizing into a false red.

test('a flood of EPHEMERAL keys can never evict a DURABLE one', () => {
  const state = createState();
  poser(state, 'doc-seen-agent-A', { seen: ['doc'] });
  for (let i = 0; i < 50; i += 1) poser(state, `plan-agent-B--inv-${i}`, { segments: [] });

  evict(state, 4, 3);

  assert.ok(clefs(state).includes('doc-seen-agent-A'),
    "an agent's memory was evicted by ANOTHER agent's plans: one busy agent would erase the "
    + 'whole fleet, one re-delivered `once` at a time, in silence');
  assert.equal(clefs(state).filter((k) => k.startsWith('plan-')).length, 3,
    'the ephemeral budget must be enforced too — otherwise the ceiling is decorative');
});

test('each class evicts its OWN coldest, and the order is the LRU order', () => {
  const state = createState();
  for (const n of ['A', 'B', 'C']) poser(state, `doc-seen-${n}`, { seen: [] });
  for (const n of [1, 2, 3]) poser(state, `plan-x--inv-${n}`, { segments: [] });

  // A is the coldest durable, 1 the coldest plan — until A is READ.
  touch(state, 'doc-seen-A');
  evict(state, 2, 2);

  assert.ok(clefs(state).includes('doc-seen-A'), 'reading is a USE: the entry just read must not be the one dropped');
  assert.ok(!clefs(state).includes('doc-seen-B'), 'the coldest DURABLE goes, and it is B once A has been touched');
  assert.ok(!clefs(state).includes('plan-x--inv-1'), 'the coldest PLAN goes, independently of the durable class');
  assert.ok(clefs(state).includes('plan-x--inv-3'), 'and the youngest plan stays');
});

test('the classes are told apart by the store PREFIX, never by guessing', () => {
  assert.equal(isEphemeral('plan-abc--inv-1'), true);
  assert.equal(isEphemeral('doc-seen-abc'), false);
  assert.equal(isEphemeral('remainder-abc'), false);
  assert.equal(isEphemeral('turn-count-abc'), false,
    'a key wrongly classed as ephemeral would be evicted on the wrong budget — and a turn counter '
    + 'lost silently re-arms every `smart` document');
});

// ⚠️ THE THREE CELLS BELOW EXIST BECAUSE OF MUTATION, NOT BECAUSE OF A BUG.
//    Each kills a mutant the suite TRAVERSED without DISTINGUISHING — the only
//    judge that asks "does this test tell anything apart?".

test('SIZE adds the two classes — a subtraction would report a plausible number', () => {
  const e = createState();
  poser(e, 'doc-seen-a', {});
  poser(e, 'doc-seen-b', {});
  poser(e, 'plan-x--inv-1', {});
  assert.equal(taille(e), 3,
    'size must SUM the two maps: `durable - ephemere` yields 1 here, a number that looks like a '
    + 'state count and is not one');
});

test('EVICT with no ephemeral ceiling given falls back to the DECLARED default', () => {
  const e = createState();
  for (let i = 0; i < 3; i += 1) poser(e, `plan-x--inv-${i}`, {});
  assert.equal(evict(e, 0), 0,
    'called with two arguments the ephemeral budget must be the module default (far above 3): a '
    + 'hardcoded `false` in that ternary would silently apply the DURABLE ceiling to the plans');
  assert.equal(clefs(e).length, 3, 'and nothing may be dropped');
  assert.equal(evict(e, 0, 1), 2, 'given explicitly, the ceiling is the one passed');

  // 🔴 AND THE DEFAULT MUST REALLY BITE — the cell above did NOT prove it, and
  //    CI said so: the mutant turning that ternary into `false` survived. With
  //    it, the ceiling becomes `undefined`, every `size > undefined` is false,
  //    and the ephemeral class STOPS BEING BOUNDED AT ALL — the exact unbounded
  //    growth this module exists to forbid, reachable by any caller that omits
  //    one argument. Proving "nothing is dropped below the default" is not
  //    proving the default exists; only crossing it is.
  const full = createState();
  for (let i = 0; i < MAX_EPHEMERAL + 1; i += 1) poser(full, `plan-y--inv-${i}`, {});
  assert.equal(evict(full, 0), 1,
    'one over the DECLARED default must be dropped: without a real fallback the ephemeral class '
    + 'grows for ever, silently, on a daemon that runs for weeks');
  assert.equal(clefs(full).length, MAX_EPHEMERAL, 'and it lands exactly on the ceiling');
});

// ═══════════════════════════════════════════════════════════════════════
// THE EPHEMERAL CLASS IS BOUNDED IN BYTES TOO (2026-10-01)
// ═══════════════════════════════════════════════════════════════════════
// 🔴 MEASURED 2026-09-20: 1 787 plans reached 35 MB of snapshot at LESS THAN HALF
//    the key ceiling — a count never bounded the memory. These cells drive the
//    byte ceiling through the real `set`/`evict`, never a hand-built state.

/** The exact total a state must carry: the sum of the weights of what it holds. */
const heldBytes = (e) => [...e.ephemeral.values()].reduce((n, v) => n + weightOf(v), 0);

test('BYTES: the coldest plan leaves when the BYTE ceiling bites, far below the KEY ceiling', () => {
  const e = createState();
  const plan = { segments: ['x'.repeat(1000)] }; // ~1 KB each
  for (let i = 0; i < 5; i += 1) poser(e, `plan-s--inv-${i}`, plan);
  const one = weightOf(plan);
  assert.equal(e.ephemeralBytes, 5 * one, 'the running total is the sum of the five weights');
  // A byte ceiling of 3 plans, a key ceiling of 100: only bytes can bite.
  assert.equal(evict(e, 100, 100, 3 * one), 2, 'two plans over the byte ceiling are dropped');
  assert.deepEqual(clefs(e), ['plan-s--inv-2', 'plan-s--inv-3', 'plan-s--inv-4'],
    'the COLDEST go first (insertion order is the LRU)');
  assert.equal(e.ephemeralBytes, 3 * one, 'and the total follows what is still held');
  assert.equal(evict(e, 100, 100, 3 * one), 0, 'exactly AT the byte ceiling nothing is dropped');
});

test('BYTES: the YOUNGEST plan is never evicted, even alone above the ceiling (it is the action in flight)', () => {
  const e = createState();
  poser(e, 'plan-s--old', { segments: ['a'.repeat(500)] });
  poser(e, 'plan-s--live', { segments: ['b'.repeat(5000)] });
  assert.equal(evict(e, 100, 100, 10), 1, 'the old plan goes');
  assert.deepEqual(clefs(e), ['plan-s--live'],
    'the live plan stays although it alone exceeds the ceiling: evicting it would make the late '
    + 'frames of a running action deliver NOTHING, in silence');
  assert.equal(evict(e, 100, 100, 10), 0, 'and it is never pushed out on a second pass either');
});

test('BYTES: the DURABLE class is never touched by byte pressure, and its values never count', () => {
  const e = createState();
  poser(e, 'doc-seen-s', { seen: ['y'.repeat(50000)] });
  poser(e, 'plan-s--a', { segments: ['p'] });
  poser(e, 'plan-s--b', { segments: ['q'] });
  assert.equal(e.ephemeralBytes, weightOf({ segments: ['p'] }) + weightOf({ segments: ['q'] }),
    'a 50 KB durable record must weigh NOTHING in the ephemeral total');
  evict(e, 100, 100, 1);
  assert.ok(clefs(e).includes('doc-seen-s'), 'byte pressure on plans can never evict an agent\'s memory');
});

test('BYTES: the running total equals the held bytes after EVERY kind of mutation', () => {
  const e = createState();
  poser(e, 'plan-a--1', { s: ['é'.repeat(10)] }); // accents: UTF-8 bytes, never characters
  assert.equal(e.ephemeralBytes, heldBytes(e), 'after a first write');
  assert.equal(weightOf({ s: ['é'] }), Buffer.byteLength('{"s":["é"]}', 'utf8'),
    'the unit is the UTF-8 BYTE (an accent is two), never a character');
  poser(e, 'plan-a--1', { s: ['short'] });
  assert.equal(e.ephemeralBytes, heldBytes(e), 'after an OVERWRITE (the old weight is withdrawn)');
  poser(e, 'plan-a--2', { s: ['z'.repeat(300)] });
  touch(e, 'plan-a--1');
  assert.equal(e.ephemeralBytes, heldBytes(e), 'after a TOUCH (moving a key changes no weight)');
  evict(e, 100, 1, MAX_EPHEMERAL_BYTES);
  assert.equal(e.ephemeralBytes, heldBytes(e), 'after a KEY eviction');
  poser(e, 'plan-b--1', { s: ['w'] });
  purge(e, 'plan-a');
  assert.equal(e.ephemeralBytes, heldBytes(e), 'after a PURGE');
  assert.deepEqual(clefs(e), ['plan-b--1']);
  assert.equal(e.weights.size, 1, 'no weight survives the key it belonged to');
});

test('BYTES: with no byte ceiling given, the DECLARED default bites', () => {
  assert.equal(MAX_EPHEMERAL_BYTES, 16 * 1024 * 1024, 'the sizing written in the module: 16 MiB');
  const e = createState();
  const big = { s: ['k'.repeat(3.5 * 1024 * 1024)] }; // 3.5 MiB: five = 17.5, four = 14
  for (let i = 0; i < 5; i += 1) poser(e, `plan-d--${i}`, big);
  assert.equal(evict(e, 100, 100), 1,
    'five 3.5 MiB plans exceed 16 MiB, four do not: without a real fallback the byte ceiling is OFF');
  assert.ok(e.ephemeralBytes <= MAX_EPHEMERAL_BYTES);
});

// ═══════════════════════════════════════════════════════════════════════
// ⑧ THE SNAPSHOT IS NOT WRITTEN ON EVERY MUTATION (2026-08-21)
// ═══════════════════════════════════════════════════════════════════════
//
// 🔴 THE DEFECT: the shell rewrote the WHOLE snapshot on EVERY state write —
//    O(total state) of disk per tool call. Invisible at the old 512 ceiling; at
//    4096 + 2048 it is megabytes per action, on a machine with an open work item
//    on SSD wear. It surfaced as a TEST TIMEOUT, not as a design review.
// 🛑 THE PROPERTY THIS CELL NOW PROVES, and it is the RESTATED one: a CLEAN
//    restart loses NOTHING, and a `kill -9` loses at most the last N mutations —
//    i.e. at most N documents delivered once more, never a wrong action.
// ⚠️ THE FILE'S EXISTENCE IS THE OBSERVABLE, deliberately: it is a FACT of the
//    filesystem, not a counter we would have to trust. Deleting it between the
//    two halves is what turns "it was written at some point" into "it was
//    written EXACTLY on the Nth mutation and not once in between".
test('COUNT + CLEAN EXIT: one snapshot per N mutations, carrying the CURRENT state', () => {
  const filePath = path.join(TMP, 'cadence', 'snapshot.json');
  // ⚠️ A THUNK-FREE local: everything here is built INSIDE the callback, which is
  //    what makes Stryker's perTest coverage map these mutants to this cell.
  let onOutput = null;
  const s = createMemoryStore({ snapshotPath: filePath, onExit: (fn) => { onOutput = fn; return () => { onOutput = null; }; } });

  // ── ① N−1 mutations write NOTHING. Under the old behaviour the file existed
  //    after the FIRST one, so this half alone forbids the return of "one write
  //    per mutation".
  for (let i = 1; i < PERSIST_EVERY; i += 1) s.saveState('doc-seen-', 'sess', { i });
  assert.equal(fs.existsSync(filePath), false,
    `${PERSIST_EVERY - 1} mutations must not have touched the disk — one snapshot per write is O(total state) per tool call`);

  // ── ② the Nth writes, exactly once, and carries the state as it is NOW.
  s.saveState('doc-seen-', 'sess', { i: PERSIST_EVERY });
  assert.equal(fs.existsSync(filePath), true, 'the Nth mutation must flush');
  const written = new Map(JSON.parse(fs.readFileSync(filePath, 'utf8')));
  assert.deepEqual(written.get('doc-seen-sess'), { i: PERSIST_EVERY },
    'a stale snapshot is worse than a rare one: what is written must be the CURRENT state, not the state at the last write');

  // ── ③ THE PERIOD IS REALLY N, not "once and then whenever". The file is
  //    removed; nothing may recreate it until the count comes round again. This
  //    is the half that kills an off-by-one in the threshold.
  fs.rmSync(filePath);
  for (let i = 1; i < PERSIST_EVERY; i += 1) s.saveState('doc-seen-', 'sess', { tour2: i });
  assert.equal(fs.existsSync(filePath), false, 'the counter must RESET on a write, not drift');
  s.saveState('doc-seen-', 'sess', { tour2: PERSIST_EVERY });
  assert.equal(fs.existsSync(filePath), true, 'and the next full cycle writes again');

  // ── ④ THE CLEAN EXIT PERSISTS WHAT THE COUNT HAD NOT. Without this authority a
  //    stale-code restart (exit 90, the daemon's most frequent death) would lose
  //    up to N−1 mutations EVERY time an agent edits this repository.
  fs.rmSync(filePath);
  s.saveState('doc-seen-', 'sess', { final: true });
  assert.equal(typeof onOutput, 'function', 'a store with a snapshot path must REGISTER its exit hook, or the second authority does not exist');
  onOutput();
  assert.deepEqual(new Map(JSON.parse(fs.readFileSync(filePath, 'utf8'))).get('doc-seen-sess'), { final: true },
    'a clean exit must write the mutations the count was still holding');

  // ── ⑤ AND AN EXIT WITH NOTHING PENDING WRITES NOTHING. Otherwise the flush
  //    puts back one full O(total state) write on a path that runs ten times in
  //    two minutes while an agent edits this repo.
  fs.rmSync(filePath);
  assert.equal(s.flush(), false, 'an empty backlog has nothing to save');
  assert.equal(fs.existsSync(filePath), false, 'and it must not have written anyway');

  s.close();
  assert.equal(onOutput, null, 'close() releases the listener — a store must not pile handlers onto a long-lived emitter');
});

// ⚠️ THE DECISIONS, REACHED DIRECTLY — the rule lives in the pure module PRECISELY
//    because Stryker never mutates the I/O shell, so it must also be JUDGED there.
test('PERSIST TICK: the backlog grows, fires on the Nth, and resets', () => {
  assert.deepEqual(persistTick(0, 3), { pending: 1, persist: false }, 'the first mutation only increments');
  assert.deepEqual(persistTick(1, 3), { pending: 2, persist: false });
  assert.deepEqual(persistTick(2, 3), { pending: 0, persist: true },
    'the Nth writes AND clears the backlog: not clearing it would write on every mutation from then on');
  assert.deepEqual(persistTick(0, 1), { pending: 0, persist: true },
    'N = 1 must degrade to the historical behaviour — one write per mutation, no special case');
  assert.deepEqual(persistTick(5, 3), { pending: 0, persist: true },
    'a backlog already past the threshold still fires: a strict `>` would let it run away for ever');
});

test('SHOULD FLUSH: a clean exit writes only when something is pending', () => {
  assert.equal(shouldFlush(0), false, 'an empty backlog must not trigger a full snapshot write');
  assert.equal(shouldFlush(1), true, 'one unwritten mutation is exactly what the exit authority exists for');
});

test('PERSIST_EVERY IS A REAL NUMBER, and its bounds are the ones written down', () => {
  assert.equal(typeof PERSIST_EVERY, 'number');
  assert.ok(PERSIST_EVERY > 16,
    'below the 16 declared frames a full snapshot is still written once per action: the defect intact, with extra code');
  assert.ok(PERSIST_EVERY < 1024,
    'above that, one kill -9 re-delivers a whole session worth of documents — a flood, no longer "one extra delivery"');
});

test('EVICT returns what it removed across BOTH classes, added', () => {
  const e = createState();
  poser(e, 'doc-seen-a', {});
  poser(e, 'doc-seen-b', {});
  poser(e, 'plan-x--inv-1', {});
  poser(e, 'plan-x--inv-2', {});
  assert.equal(evict(e, 1, 1), 2,
    'one durable and one ephemeral were dropped: a SUBTRACTION would report 0, i.e. "nothing was '
    + 'evicted" while the memory just shrank');
});

// ── WHICH KEYS THE DISK OWNS ────────────────────────────────────────────
// 🛑 REACHED DIRECTLY, AND THAT IS THE WHOLE POINT OF THIS CELL. Exercised only
//    THROUGH the I/O shell, this decision showed **2 mutants with NO COVERAGE**
//    on its first run — Stryker saw no test at all, exactly the defect the
//    header of this file records (45 survivors out of 45 on 2026-08-20). A
//    decision is proven where it is TAKEN, never where it is consumed.
// 🔑 WHAT IT PROTECTS, in one sentence: inverted, the DURABLE class would live
//    in RAM and die with the daemon (every `once` re-delivered to the whole
//    fleet, silently) while the EPHEMERAL class would cost one disk write per
//    frame per action on a machine whose SSD wear is a declared budget.
test('the DURABLE class is written through, the EPHEMERAL one is not', () => {
  // The three durable prefixes, written LITERALLY: they are the contract, and
  // reading them from the module would prove `x === x`.
  for (const p of ['doc-seen-', 'turn-count-', 'remainder-', 'ctxroute-seen-']) {
    assert.equal(isWriteThrough(key(p, 'sess')), true,
      `${p} stopped being written through: its loss re-delivers a document, which is the visible bug`);
  }
  assert.equal(isWriteThrough(key('plan-', 'sess--inv-1')), false,
    'an ephemeral key became write-through: one disk write per frame per action, for a state that dies with the action');

  // ⚠️ ANTI-VACUITY — the two answers must actually DIFFER. A function stuck on
  //    `true` satisfies every durable assertion above, and a cell that cannot
  //    tell a constant from a decision measures nothing.
  assert.notEqual(isWriteThrough(key('doc-seen-', 's')), isWriteThrough(key('plan-', 's')),
    'the classification returns the same answer for both classes: it is a constant, not a decision');

  // The classification is the EXACT complement of `isEphemeral` — a second list
  // of prefixes would be a second truth about the same keys.
  for (const k of ['doc-seen-x', 'plan-y', '', 'plan', 'planX-']) {
    assert.equal(isWriteThrough(k), !isEphemeral(k),
      `the two classifications disagree on ${JSON.stringify(k)}: there is a second enumeration somewhere`);
  }
});
