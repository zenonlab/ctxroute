// ═══════════════════════════════════════════════════════════════════════
// collect-scope-pure.js — the corpus is COLLECTED once per ACTION, never
// once per frame.
// ═══════════════════════════════════════════════════════════════════════
//
// 🔴 MEASURED 2026-09-18, AND IT IS THE SAME DEFECT `freshness-scope-pure.js`
//    CLOSED ONE LAYER DOWN. The harness opens ONE connection PER FRAME and an
//    action is 32 frames, so `collect-core.collectAll` — **6.36 ms on the real
//    corpus with the resident cache armed** — ran 32 times to answer a question
//    whose answer cannot change between them. On a real 32-frame action:
//    **282.92 ms of single-threaded CPU, of which ~198 ms was that
//    recomputation.**
// ✅ MEASURED AFTER, byte-for-byte differential on that same action:
//    **510.7 ms → 143 ms**, 25 emissions and 190,276 characters IDENTICAL,
//    ONE real collection instead of 32.
// 🔑 WHY IT MATTERS BEYOND LATENCY, and the reason is already written in
//    `freshness-scope.md`: the daemon is SINGLE-THREADED, so every millisecond
//    spent here is a millisecond during which it accepts nobody and does not
//    drain its sockets — and the kernel then refuses connections on a server
//    that is perfectly alive. The same fix one layer down took lost connections
//    from 30 of 384 to 2, then to zero on production.
//
// 🛑 THIS IS NOT A CORPUS CACHE, AND THE DISTINCTION IS LOAD-BEARING.
//    `corpus.js` owns corpus residency and its KERNEL invalidation; that layer
//    decides when the knowledge on disk has moved, and nothing here may second-
//    guess it. This table remembers only that ONE ACTION already had its
//    accumulator built, and the record dies with the entry. A doc edited
//    between two actions is picked up by the next action's first frame, exactly
//    as before.
// ⚠️ AND THE WINDOW IS DECLARED, NEVER HIDDEN: a doc edited between frame 1 and
//    frame N of the SAME action is served as it was at frame 1. That is bounded
//    by one tool call, it is the SAME residual `freshness-scope-pure.js`
//    declares for the code, and it is the price of delivering one coherent
//    action instead of 32 differently-dated halves.
//
// 🛑 FAILS TOWARDS MORE WORK, NEVER TOWARDS STALE KNOWLEDGE: no table, no
//    `tool_use_id`, or an eviction ⇒ COLLECT. Every caller unable to name its
//    action (a spawned hook, a test, a harness with no `tool_use_id`) therefore
//    keeps the historical behaviour BYTE FOR BYTE — which is what leaves the
//    spawn lane and every differential untouched (extension contract §6).
// 🛑 AN INVERTED CONDITION HERE WOULD SERVE ONE ACTION'S DOCUMENTS TO ANOTHER,
//    silently. That is why the decision lives in a PURE module, mutated, and
//    not in the I/O shell where Stryker never looks — the same reason its twin
//    was extracted on 2026-08-31.
// ═══════════════════════════════════════════════════════════════════════

'use strict';

// ⚠️ SMALLER THAN THE FRESHNESS CEILING (4096) ON PURPOSE: an entry here holds
//    a whole ACCUMULATOR, where its twin holds the integer 1. The client opens
//    at most one connection at a time (`http-lane.md`), so the live set is a
//    handful. 🛑 BUT A COUNT NEVER BOUNDS A SIZE — see `MAX_BODY_CHARS`.
const MAX_INVOCATIONS = 64;

// 🔴 THE PRODUCTION LEAK, MEASURED 2026-11-26. This line used to say an entry
//    held "tens of KB". FALSE: an accumulator carries the WHOLE parsed corpus
//    (`acc.bodies` + `acc.decls` for 3,279 documents, 4.54 M body characters,
//    8.5 MB of heap on the live daemon, 22 MB in a cold process), because
//    `collectAll` parses every document afresh and the retained strings keep
//    their parent texts alive. 64 of them = ~550 MB that the production daemon
//    held for ever: private memory 662 → 826 MB in 25 min on a machine with no
//    page file, where committed memory is what stops a local model loading.
//    Replayed on an isolated copy: heap 7 → 567 MB, flat exactly from the
//    64th action on.
// ✅ THE CURE IS A SECOND CEILING, IN CHARACTERS, whichever bites first — the
//    same lesson `memory-store-pure.MAX_EPHEMERAL_BYTES` paid for one layer
//    down. 32 Mi characters = 7 accumulators of today's corpus (~60 MB of
//    heap): seven actions whose frames are still arriving at the same moment
//    is already beyond anything measured. An eviction mid-action only costs
//    ONE re-collection (6.36 ms), never knowledge.
// ⚠️ THE WEIGHT IS THE BODY CHARACTERS, A PROXY, AND IT IS DECLARED AS SUCH: it
//    tracks the corpus text an entry pins (bodies 18 MB, decls 17 MB, both 22 MB
//    measured: they share the same parent strings), costs ~1 ms per action, and
//    a corpus that grows makes the ceiling hold FEWER entries — never more MB.
const MAX_BODY_CHARS = 32 * 1024 * 1024;

/**
 * The characters an accumulator pins: the sum of its string bodies.
 * ⚠️ TOTAL: anything that is not an object of strings weighs 0, and the COUNT
 *    ceiling still bounds such entries.
 * @param {object} acc
 * @returns {number}
 */
function weightOf(acc) {
  const bodies = /** @type {any} */ (acc).bodies;
  if (bodies === null || typeof bodies !== 'object') return 0;
  let chars = 0;
  for (const body of Object.values(bodies)) {
    if (typeof body === 'string') chars += body.length;
  }
  return chars;
}

/** A fresh, empty table. One per daemon instance, never persisted — losing it
 *  on restart degrades to "collect once more", never to stale knowledge. */
function createState() {
  return new Map();
}

/**
 * The accumulator already built for this action, or `null`.
 *
 * 🛑 `null` IS THE FAIL-SAFE ANSWER and the caller must read it as "collect":
 *    no table, or no invocation id, can never mean "there is nothing to serve".
 *
 * @param {Map<string, {acc: object, weight: number}>|null|undefined} state tracking table, mutated
 * @param {unknown} invocationId `tool_use_id` of the action, or ''
 * @returns {object|null} the memoised accumulator, or null when it must be built
 */
function lookup(state, invocationId) {
  if (!(state instanceof Map)) return null;
  if (typeof invocationId !== 'string' || invocationId === '') return null;
  if (!state.has(invocationId)) return null;
  const entry = state.get(invocationId);
  // ⚠️ RE-INSERT ON THE YOUNG END: an action still receiving frames must never
  //    be the one an eviction sacrifices — that would make the LONGEST actions,
  //    the ones this exists for, pay the most. Same rule as its twin.
  state.delete(invocationId);
  state.set(invocationId, entry);
  return entry.acc;
}

/**
 * Remember the accumulator built for this action, and evict down to the cap.
 *
 * ⚠️ A NON-OBJECT IS NEVER STORED: handing back something a caller would then
 *    read fields off is how a memo turns into a silent wrong answer. Refusing
 *    to store simply means the next frame collects again.
 *
 * @param {Map<string, {acc: object, weight: number}>|null|undefined} state tracking table, mutated
 * @param {unknown} invocationId `tool_use_id` of the action, or ''
 * @param {unknown} acc accumulator to memoise
 * @param {number} [maxInvocations] count ceiling, overridable for tests
 * @param {number} [maxBodyChars] character ceiling, overridable for tests
 * @returns {boolean} true when it was stored
 */
function remember(state, invocationId, acc, maxInvocations, maxBodyChars) {
  if (!(state instanceof Map)) return false;
  if (typeof invocationId !== 'string' || invocationId === '') return false;
  if (acc === null || typeof acc !== 'object') return false;

  state.delete(invocationId);
  state.set(invocationId, { acc, weight: weightOf(acc) });
  const cap =
    Number.isInteger(maxInvocations) && maxInvocations > 0 ? maxInvocations : MAX_INVOCATIONS;
  const charCap =
    Number.isInteger(maxBodyChars) && maxBodyChars > 0 ? maxBodyChars : MAX_BODY_CHARS;
  // 🛑 THE TOTAL IS RE-SUMMED FROM THE ENTRIES, NEVER KEPT AS A RUNNING COUNTER:
  //    at most 64 additions, and a counter that drifts from what is held is
  //    exactly the silent defect a ceiling exists to rule out.
  let chars = 0;
  for (const entry of state.values()) chars += entry.weight;
  // ⚠️ A LOOP that drains down to BOTH ceilings, oldest first. 🛑 `size > 1`:
  //    the YOUNGEST entry is never evicted, even alone above the character
  //    ceiling — it is the action in flight, and evicting it would make every
  //    one of its frames collect again (the pre-memo cost, for ever).
  while (state.size > cap || (chars > charCap && state.size > 1)) {
    const oldest = state.keys().next().value;
    chars -= state.get(oldest).weight;
    state.delete(oldest);
  }
  return true;
}

module.exports = { createState, lookup, remember, MAX_INVOCATIONS, MAX_BODY_CHARS };
