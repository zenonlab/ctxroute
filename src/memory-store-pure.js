// ═══════════════════════════════════════════════════════════════════════
// MEMORY-STORE-PURE — the DECISIONS of a daemon's state. Zero I/O.
// ═══════════════════════════════════════════════════════════════════════
//
// 🛑 EXTRACTED FROM `memory-store.js` ON PURPOSE (2026-08-20), and the reason is
//    the house rule that has already bitten here: a decision buried inside an
//    I/O shell is a decision NOBODY MUTATES — Stryker never touches an I/O file
//    (equivalent mutants guaranteed), so the LRU, the ceiling and the shape
//    validation would have shipped measured by nothing. `scope-reach-pure.js`
//    was born the same way, and it was `/stack-audit` that found it.
// ⚠️ WHAT LIVES HERE: everything that DECIDES — which key wins, which scope is
//    evicted, what a snapshot is allowed to contain. What lives next door:
//    reading and writing the file, and nothing else.
// ⚠️ A `Map`, never a plain object: insertion order is part of the contract (it
//    IS the LRU, with no second structure), and a session id is arbitrary text
//    from a harness — on an object, `__proto__` is not a key but an assignment
//    to the prototype.
// ═══════════════════════════════════════════════════════════════════════

'use strict';

// 🛑 A CEILING IN THE SAME GESTURE AS THE WRITER — the space doctrine, applied
//    to RAM. A daemon runs for weeks and no payload ever says "this session is
//    over". Unbounded growth is not "a big number", it is a DATED outage.
// ⚠️ THE BOUND IS A COUNT, NEVER AN INFERENCE ABOUT DEATH. We do not guess that
//    a session ended — that is undecidable from here, and guessing it is what
//    this whole refactor removes. We keep the N most recently used and drop the
//    coldest: no clock, no liveness probe, nothing to tune.
// ⚠️ Eviction hits the LEAST RECENTLY USED — by construction the scope nobody
//    has touched. Losing one costs at most one extra delivery.
// 🔴 THIS LINE READ "512: far above any real fleet use" UNTIL 2026-08-21, AND IT
//    WAS WRITTEN BEFORE THE SIZING WAS STATED. The target is HUNDREDS of
//    parallel agents; the number, and above all the single shared ceiling, were
//    sized for a handful. A comment that reassures about a figure nobody
//    re-derived is exactly how a limit ships unnoticed — the arithmetic now
//    lives below, in the open, so the next reader can refute it.
const MAX_SCOPES = 4096;

// 🔴 TWO CLASSES OF KEY, TWO LIFETIMES — AND MIXING THEM IN ONE LRU IS A DEFECT
//    THE MAINTAINER'S SIZING EXPOSED (2026-08-21). The target is **hundreds of
//    parallel agents**, and the keys of this map do not age alike:
//      · DURABLE (`doc-seen-`, `turn-count-`, `remainder-`) — one per agent
//        scope, alive as long as that agent is. Losing one costs a re-delivery.
//      · EPHEMERAL (`plan-`) — one per tool INVOCATION, useful only while the
//        frames of that single action are running. Measured on the live install:
//        **544 of 615 state files (88 %) were plans.**
//    With a single ceiling, the ephemeral flood EVICTS THE DURABLE: one busy
//    agent would erase every other agent's memory in a few hundred tool calls,
//    and each eviction re-delivers a `once`. Silent, and it scales with the very
//    thing we are sizing for.
// ⚠️ 🛑 THE FIX IS A CEILING PER CLASS, never a bigger number: growth of one
//    class must not be payable by the other. Arithmetic, written so it can be
//    re-checked: 3 durable keys per agent ⇒ 4096 ≈ **1300 simultaneous agents**;
//    plans die within their action, so 2048 covers far more concurrent
//    invocations than a fleet can have in flight. Order of magnitude of the
//    memory held: a few MB. If you change a number, change this paragraph.
const EPHEMERAL_PREFIX = 'plan-';
const MAX_EPHEMERAL = 2048;

// 🔴 A CEILING IN KEYS NEVER BOUNDED THE MEMORY — MEASURED 2026-09-20, CLOSED 2026-10-01.
//    A plan weighs 19 KB on average and 168 KB at worst, so 1 787 plans reached
//    35 MB of snapshot at LESS THAN HALF of `MAX_EPHEMERAL`, rewritten whole at
//    every persist (183 ms of `JSON.stringify` on the serving thread). The KEY
//    ceiling bounds a COUNT; what fills the disk and the loop is BYTES. Both
//    ceilings now hold, whichever bites first.
// 📐 SIZING, written so it can be refuted: a plan only matters while ITS action
//    runs (well under a second of frames). 16 MiB keeps ~880 average plans or
//    ~100 worst-case ones in flight at once — above the hundreds of parallel
//    agents this is sized for, each with ONE action in flight — and caps the
//    ephemeral half of a snapshot at 16 MiB instead of an unbounded figure.
// ⚠️ The unit is the UTF-8 BYTE of the JSON the snapshot writes (`weightOf`),
//    never a character: this corpus is French, and an accent is two bytes.
// 🛑 THE YOUNGEST PLAN IS NEVER EVICTED, even alone above the ceiling: it is the
//    one whose frames are running RIGHT NOW. Evicting it would make the late
//    frames of a live action deliver nothing — the exact silent loss the
//    snapshot cell of 2026-09-20 exists to forbid.
const MAX_EPHEMERAL_BYTES = 16 * 1024 * 1024;

// ═══════════════════════════════════════════════════════════════════════
// THE STATE-STORE REGISTRY (23/09/2026) — a per-scope store is declared ONCE, HERE
// ═══════════════════════════════════════════════════════════════════════
// 🔴 WHY: a store's prefix lived in THREE hand-written lists — the lock classes
//    (`store-resolve.js` TURN_KEYS/DOC_KEYS), the PreCompact sweep (`ctxroute-reset.js`)
//    and the disk-eviction classes (`state-eviction-pure.js` DURABLE_PREFIXES) — kept in
//    agreement only by cells that parsed one file's literal to compare it with another's.
//    Shipping `category-` meant editing all three. Now each consumer DERIVES its list here,
//    so a new store is one line and the three can no longer disagree.
// Fields: `prefix` (the key is `<prefix><scopeId>`) · `lock` — which lock guards it,
//    `'doc'` (`store-resolve.docLockDir`, the injection state) or `'turn'` (`turnLockDir`,
//    the turn counter: it moves once per human turn, and merging the two would queue every
//    frame behind it) · `durable` — alive as long as its agent (count ceiling only, never
//    aged out) or ephemeral (dies with its action). Every store is SWEPT at PreCompact:
//    compaction empties the real context, so every per-scope memory restarts from zero.
// 🛑 ORDER IS THE PURGE ORDER, kept identical to the historical sweep.
// ⚠️ A FUNCTION, never a module-level literal (static mutants — cf `stryker-usage`).
function stateStores() {
  return [
    { prefix: 'doc-seen-', lock: 'doc', durable: true },
    // Legacy relic: still swept and evicted so an old install's files do not outlive it.
    { prefix: 'ctxroute-seen-', lock: 'doc', durable: true },
    { prefix: 'turn-count-', lock: 'turn', durable: true },
    { prefix: EPHEMERAL_PREFIX, lock: 'doc', durable: false },
    { prefix: 'remainder-', lock: 'doc', durable: true },
    // `category`'s per-scope role state (22/09/2026): written in the SAME gesture as
    // `doc-seen-`, hence the SAME lock — a separate one would let the two race.
    { prefix: 'category-', lock: 'doc', durable: true },
    // `wrapUp`'s per-scope record (2026-10-04): the last context observation, the
    // nudges spent and whether this context is settled. Written once per human turn
    // (the sensor) and once per end of turn (the judge) — the TURN rhythm, hence the
    // turn lock: the injection lock is taken on every action and would queue frames
    // behind a judge for nothing. Purged at compaction like every store: a new
    // context re-arms the option.
    { prefix: 'wrap-up-', lock: 'turn', durable: true },
    // `wrapUp`'s record of the files a SESSION wrote (2026-10-04), so a judge
    // judges this session's work and not every agent's in the same repository.
    // Keyed by the SESSION (sub-agents' writes included: their work is the
    // session's), written after each file write, read at the end of turn — the
    // turn lock, never the injection's. Purged at compaction like the rest.
    { prefix: 'touched-', lock: 'turn', durable: true },
    // `cost`'s per-scope reading (2026-11-09): what this context received since its last
    // compaction. Written under the doc lock by the deciding frame, only when a doc watches.
    { prefix: 'cost-', lock: 'doc', durable: true },
  ];
}

// ═══════════════════════════════════════════════════════════════════════
// HOW OFTEN THE SNAPSHOT IS WRITTEN — a COUNT, and the daemon's CLEAN EXIT.
// ═══════════════════════════════════════════════════════════════════════
//
// 🔴 THE DEFECT, MEASURED 2026-08-21 AND IT SURFACED AS A TEST TIMEOUT, NOT AS A
//    DESIGN REVIEW — which is the honest way to say nobody had measured it. The
//    shell rewrote the WHOLE snapshot on EVERY state write: O(total state) of
//    disk per tool call. Invisible while the ceiling was 512; at the sizing this
//    project targets (hundreds of parallel agents, ceilings 4096 + 2048) it is
//    megabytes written per action, on a machine with an open work item on SSD
//    wear.
//
// 🛑 TWO AUTHORITIES, NOT ONE, AND NEITHER IS A CLOCK.
//    ① a COUNT of mutations (`persistTick`) — a FACT this module owns;
//    ② the daemon's own CLEAN EXIT (`shouldFlush`) — an EVENT the runtime tells
//       us about.
//    A count ALONE still writes far too often for nothing at low traffic. A
//    clean exit ALONE loses everything on `kill -9`, and this daemon is killed
//    on purpose every time its code changes (`watchOwnCode` ⇒ exit 90). TOGETHER
//    the worst case is bounded and small.
// 🛑 NO TIMER, EVER — no `setInterval` flush, no debounce, no TTL. A temporal
//    call is detected by AST here and the budget admits only `distant` and
//    `undecidable` as motives; neither fits a count the process itself holds.
//
// 🛑 WHAT THE PROVEN PROPERTY BECOMES, SAID PLAINLY. It was *"the state survives
//    a restart"*. It is now *"the state survives a CLEAN restart ENTIRELY, and a
//    `kill -9` loses at most the last N mutations"*. **Losing a mutation costs at
//    most a RE-DELIVERY of a document — never a wrong action, never a corrupt
//    state.** That is the whole reason this trade is acceptable, and it is the
//    same cost the architecture already accepts in three other places (LRU
//    eviction, a fail-open corrupt snapshot, a lock-less local decision).
//
// ⚠️ N = 64, AND HERE IS THE ARITHMETIC, WRITTEN SO IT CAN BE REFUTED.
//    · LOWER BOUND — N must exceed the mutations of ONE action, or nothing is
//      fixed. The wiring declares **16 frames per tool call**, each able to
//      mutate the state; add the turn counter and the remainder queue. Any N
//      below ~20 still writes at least one full snapshot per action, i.e. the
//      defect intact with extra code. ⇒ N > 16.
//    · UPPER BOUND — the loss window. A `kill -9` loses at most N−1 = **63**
//      mutations, hence at most 63 documents delivered once more. Measured on the
//      live install, the whole state was **615 entries**: 63 is ~10 % of it, so
//      the worst case is a tenth of one machine's memory re-delivered ONCE, never
//      the memory itself. At N = 1024 the same crash would re-deliver up to 1023
//      documents — an entire session's knowledge budget, which stops being "one
//      extra delivery" and becomes a visible flood.
//    · WHAT IT BUYS — the amortised disk cost per mutation drops from S to S/64
//      (S = the whole snapshot). That is the same factor as putting the write
//      path back at the scale it was silently sized for.
//    ⚠️ 64 is not a round number chosen for looking nice: it is the power of two
//      inside [17, 1023] that sits furthest from BOTH bounds. If you move it,
//      rewrite this paragraph — a number nobody re-derives is how a limit ships
//      unnoticed, and this module has already paid that bill once (`512: far
//      above any real fleet use`).
const PERSIST_EVERY = 64;

/**
 * AUTHORITY ①: THE COUNT. One mutation happened — must the snapshot be written
 * NOW, and what is the new backlog?
 * ⚠️ PURE ON PURPOSE, and that is not cosmetic: Stryker never mutates the I/O
 *    shell, so this rule written next door would ship measured by NOTHING.
 * ⚠️ The counter RESETS on a write, it does not wrap: the backlog is "mutations
 *    NOT yet on disk", so after a write there are none by definition.
 * @param {number} pending mutations not yet written
 * @param {number} every the N above
 * @returns {{pending: number, persist: boolean}}
 */
function persistTick(pending, every) {
  const n = pending + 1;
  if (n >= every) return { pending: 0, persist: true };
  return { pending: n, persist: false };
}

/**
 * AUTHORITY ②: THE CLEAN EXIT. Is there anything the count had not yet flushed?
 * 🛑 A FLUSH WITH AN EMPTY BACKLOG MUST NOT WRITE. Writing anyway would put back
 *    one full O(total state) write on a path that runs on every stale-code exit —
 *    i.e. ten times in two minutes while an agent edits this repository.
 * @param {number} pending mutations not yet written
 * @returns {boolean}
 */
function shouldFlush(pending) {
  return pending > 0;
}

/** @param {string} k */
function isEphemeral(k) {
  return k.startsWith(EPHEMERAL_PREFIX);
}

/** @param {string} prefix @param {string} sessionId */
function key(prefix, sessionId) {
  return `${prefix}${sessionId}`;
}

/**
 * MUST THIS KEY BE WRITTEN THROUGH TO THE DISK? (2026-08-22)
 *
 * 🛑 THIS DECISION LIVES HERE AND NOT IN `memory-store.js`, AND THE REASON IS THE
 *    SAME ONE THAT PUT `persistTick` HERE: Stryker never mutates an I/O shell, so
 *    a rule written next to the `writeFileSync` would ship MEASURED BY NOTHING —
 *    an inverted test would send the DURABLE class into RAM and the EPHEMERAL one
 *    to disk, and every suite would stay green. It was written there for one
 *    commit, and that was a defect, not a shortcut.
 *
 * 🔑 WHY THE TWO CLASSES DIVERGE, since the asymmetry is the whole point. Losing a
 *    DURABLE key (`doc-seen-`, `turn-count-`, `remainder-`) re-delivers a document
 *    that was already delivered — the visible production bug. Losing an EPHEMERAL
 *    one (`plan-`) costs a RECOMPUTATION of a splitting that is deterministic by
 *    construction, and nothing else. A `plan-` is also born at EVERY tool call
 *    (88 % of the state files measured on the live install), so writing it through
 *    would cost one disk write per frame per action, on a machine whose SSD wear
 *    is a declared budget.
 *
 * ⚠️ NO SECOND LIST OF PREFIXES. The classification is `isEphemeral`, the one this
 *    module already uses to pick a map — a second enumeration would be a second
 *    truth about the same keys, and this repository has paid that bill twice.
 * ⚠️ IT ANSWERS ON THE KEY ALONE. Whether a durable store even EXISTS is the
 *    shell's business (a volatile store has none); mixing the two would make this
 *    decision depend on I/O and take it straight back out of mutation.
 *
 * @param {string} k a state key, as built by `key()`
 * @returns {boolean} true ⇒ the disk is the truth for this key
 */
function isWriteThrough(k) {
  return !isEphemeral(k);
}

/**
 * The shape of the state, declared ONCE so every function names the same thing.
 * @typedef {{durable: Map<string,object>, ephemeral: Map<string,object>,
 *   weights: Map<string,number>, ephemeralBytes: number}} StoreState
 */

/**
 * `weights` and `ephemeralBytes` belong to the EPHEMERAL class only: every write
 * and every deletion of a `plan-` key goes through this module, which is what
 * keeps the running total equal to the sum of what is held (a property cell
 * re-adds it after every kind of mutation).
 * @returns {StoreState}
 */
function createState() {
  return { durable: new Map(), ephemeral: new Map(), weights: new Map(), ephemeralBytes: 0 };
}

/**
 * The weight of a value as the snapshot will write it: UTF-8 bytes of its JSON.
 * @param {object} v
 */
function weightOf(v) {
  // ⚠️ No encoding argument: UTF-8 IS `Buffer.byteLength`'s documented default for a
  //    string, and spelling it out made an equivalent mutant (`'utf8'` → `""` also
  //    falls back to UTF-8). The UTF-8 contract is held by a cell that weighs an accent.
  return Buffer.byteLength(JSON.stringify(v));
}

/** Forgets the weight of an ephemeral key that is being deleted. */
function forgetWeight(state, k) {
  const w = state.weights.get(k);
  if (w === undefined) return;
  state.weights.delete(k);
  state.ephemeralBytes -= w;
}

/**
 * 🛑 TWO MAPS, AND THE REASON IS A COST, NOT A TASTE. A first version kept ONE
 *    map and walked it to enforce a budget per class — which made EVERY WRITE
 *    scan the whole state, i.e. a quadratic write path. It was caught the same
 *    hour by two cells timing out at 4096 entries, and it is exactly the "and at
 *    10,000?" defect this house forbids. Two maps give each class its own LRU,
 *    and eviction is back to deleting the first key: constant, amortised.
 * @param {StoreState} state
 * @param {string} k
 */
function mapFor(state, k) {
  return isEphemeral(k) ? state.ephemeral : state.durable;
}

/** @param {StoreState} state */
function set(state, k, v) {
  const m = mapFor(state, k);
  // ⚠️ DELETE THEN SET — insertion order IS the LRU, so re-writing an existing
  //    key must move it to the young end, never leave it where it was.
  m.delete(k);
  m.set(k, v);
  if (m === state.ephemeral) {
    forgetWeight(state, k);
    const w = weightOf(v);
    state.weights.set(k, w);
    state.ephemeralBytes += w;
  }
}

/** @param {StoreState} state */
function size(state) {
  return state.durable.size + state.ephemeral.size;
}

/** @param {StoreState} state */
function keys(state) {
  return [...state.durable.keys(), ...state.ephemeral.keys()];
}

/** @param {StoreState} state */
function entries(state) {
  return [...state.durable, ...state.ephemeral];
}

/**
 * ONE CLASS, ONE LRU — deleting the first key is the whole algorithm.
 * @param {Map<string, object>} m
 * @param {number} plafond
 */
function prune(m, plafond) {
  let retires = 0;
  while (m.size > plafond) { m.delete(m.keys().next().value); retires += 1; }
  return retires;
}

/**
 * The EPHEMERAL class has TWO ceilings, keys and bytes: the coldest plan leaves
 * while EITHER is exceeded — but never the last one standing (see
 * `MAX_EPHEMERAL_BYTES`: the youngest plan is the action in flight).
 * @param {StoreState} state
 * @param {number} ceiling
 * @param {number} ceilingBytes
 */
function pruneEphemeral(state, ceiling, ceilingBytes) {
  const m = state.ephemeral;
  let removed = 0;
  while (m.size > ceiling || (m.size > 1 && state.ephemeralBytes > ceilingBytes)) {
    const k = m.keys().next().value;
    m.delete(k);
    forgetWeight(state, k);
    removed += 1;
  }
  return removed;
}

/**
 * @param {StoreState} state
 * @param {number} max ceiling of the DURABLE class (one per agent scope)
 * @param {number} [maxEphemeral] KEY ceiling of the EPHEMERAL class (one per invocation)
 * @param {number} [maxEphemeralBytes] BYTE ceiling of the EPHEMERAL class
 */
function evict(state, max, maxEphemeral, maxEphemeralBytes) {
  const ephemeralCap = maxEphemeral === undefined ? MAX_EPHEMERAL : maxEphemeral;
  const ephemeralBytesCap = maxEphemeralBytes === undefined ? MAX_EPHEMERAL_BYTES : maxEphemeralBytes;
  // `Map.keys()` yields in insertion order, so the first key IS the coldest.
  // ⚠️ TWO EXPLICIT CALLS rather than a loop over pairs: a `[Map, number]` tuple
  //    widens to `number | Map` for the type checker, which then refuses
  //    `.delete` on it. The loop was prettier and untypable — and a contract the
  //    checker cannot read is a contract nobody enforces.
  return prune(state.durable, max) + pruneEphemeral(state, ephemeralCap, ephemeralBytesCap);
}

/**
 * READ = A USE. Re-inserting moves the entry to the young end.
 * ⚠️ Without this, the BUSIEST session is the one evicted: it is read at every
 *    action but rewritten only when something changes, so a pure write-order
 *    LRU would rank it as cold. Measured intent, not a refinement.
 */
function touch(state, k) {
  const m = mapFor(state, k);
  const v = m.get(k);
  if (v === undefined) return undefined;
  m.delete(k);
  m.set(k, v);
  return v;
}

/**
 * WHAT A SNAPSHOT IS ALLOWED TO CONTAIN.
 * 🛑 `JSON.parse` succeeding is NOT the guardrail — a perfectly valid JSON can
 *    carry an object where an array is expected, or a pair that is not a pair.
 *    The SHAPE check is the guardrail, and it is fail-open: what does not
 *    conform is DROPPED, never thrown. A corrupt save costs one extra
 *    delivery; a daemon refusing to start would cost the fleet its injection.
 * @param {unknown} brut
 * @param {StoreState} state
 * @param {number} max
 * @param {number} [maxEphemeral]
 */
function adopt(brut, state, max, maxEphemeral) {
  if (!Array.isArray(brut)) return 0;
  for (const paire of brut) {
    if (!Array.isArray(paire) || paire.length !== 2) continue;
    const [k, v] = paire;
    if (typeof k !== 'string' || !v || typeof v !== 'object' || Array.isArray(v)) continue;
    set(state, k, v);
  }
  evict(state, max, maxEphemeral);
  return size(state);
}

/**
 * PURGE BY PREFIX — what a compaction means: the real context was emptied, so
 * the memory of what was injected before no longer describes anything.
 * ⚠️ It is an ORDER received from the harness (an EVENT), never a deduction
 *    made here about a session being over.
 */
function purge(state, keyPrefix) {
  let n = 0;
  // ⚠️ BOTH CLASSES, ALWAYS. A compaction empties the real context: leaving the
  //    plans of that scope behind would keep a memo of an action whose context
  //    no longer exists — and forgetting one map is the silent half of a purge.
  for (const m of [state.durable, state.ephemeral]) {
    for (const k of [...m.keys()]) if (k.startsWith(keyPrefix)) { m.delete(k); forgetWeight(state, k); n += 1; }
  }
  return n;
}

module.exports = {
  key, createState, mapFor, set, size, keys, entries,
  evict, touch, adopt, purge, isEphemeral, isWriteThrough,
  persistTick, shouldFlush, stateStores, weightOf,
  MAX_SCOPES, MAX_EPHEMERAL, MAX_EPHEMERAL_BYTES, EPHEMERAL_PREFIX, PERSIST_EVERY,
};
