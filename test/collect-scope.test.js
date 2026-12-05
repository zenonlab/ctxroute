// ⚠️ DIRECT import of the mutated module — never through a re-export: the
//    perTest coverage mapping misses tests reached that way and yields phantom
//    survivors (measured 2026-07-16 on another module).
// ⚠️ Every fixture is built INSIDE a `test()`: a module-level const is a STATIC
//    mutant, covered by nothing, hence a false survivor.
import { describe, test, expect, onTestFinished } from 'vitest';
import { createState, lookup, remember, MAX_INVOCATIONS, MAX_BODY_CHARS } from '../src/collect-scope-pure.js';

describe('collect-scope-pure — one collection per ACTION', () => {
  test('a fresh table answers null: nothing has been collected yet', () => {
    expect(lookup(createState(), 'inv-1')).toBe(null);
  });

  test('what was remembered comes back, identically', () => {
    const state = createState();
    const acc = { matched: ['a'], bodies: { a: 'x' } };
    expect(remember(state, 'inv-1', acc)).toBe(true);
    expect(lookup(state, 'inv-1')).toBe(acc);
  });

  test('another action never reads this one’s accumulator', () => {
    const state = createState();
    remember(state, 'inv-1', { matched: ['a'] });
    expect(lookup(state, 'inv-2')).toBe(null);
  });

  // ── FAIL-SAFE: every question that cannot be asked answers "collect" ──
  // 🛑 These cells are the whole safety of the module: a `null` means MORE
  //    work, never "there is nothing to serve".
  test.each([
    ['no table at all', undefined],
    ['a null table', null],
    ['something that is not a Map', {}],
  ])('%s ⇒ null (collect)', (_label, state) => {
    expect(lookup(/** @type {*} */ (state), 'inv-1')).toBe(null);
  });

  test.each([
    ['an empty invocation id', ''],
    ['a missing invocation id', undefined],
    ['a non-string invocation id', 42],
  ])('%s ⇒ null (collect)', (_label, id) => {
    const state = createState();
    remember(state, 'inv-1', { matched: [] });
    expect(lookup(state, /** @type {*} */ (id))).toBe(null);
  });

  // 🛑 THE READING GUARD IS EXERCISED THROUGH A DIRECTLY-POPULATED TABLE, and
  //    that is not contrivance: the table is a plain `Map` handed over by the
  //    shell, so nothing in the type system stops another writer from putting a
  //    key in it. `remember` refuses these ids, which makes the guard in
  //    `lookup` unreachable THROUGH THAT DOOR ONLY — and a type guard on a
  //    public contract is never deleted because one door happens to be shut.
  //    Without these cells its mutants survive (measured: 5 of them).
  test('an entry stored under an EMPTY key is never served', () => {
    const state = createState();
    state.set('', { matched: ['ghost'] });
    expect(lookup(state, '')).toBe(null);
  });

  test('an entry stored under a NON-STRING key is never served', () => {
    const state = createState();
    state.set(/** @type {*} */ (42), { matched: ['ghost'] });
    expect(lookup(state, /** @type {*} */ (42))).toBe(null);
  });

  // ── The same guards on the writing side: refusing to store simply means
  //    the next frame collects again. It must NEVER throw and never store.
  test.each([
    ['no table at all', undefined],
    ['a null table', null],
    ['something that is not a Map', {}],
  ])('remember on %s ⇒ false, nothing stored', (_label, state) => {
    expect(remember(/** @type {*} */ (state), 'inv-1', { matched: [] })).toBe(false);
  });

  test.each([
    ['an empty invocation id', ''],
    ['a non-string invocation id', 7],
  ])('remember with %s ⇒ false, nothing stored', (_label, id) => {
    const state = createState();
    expect(remember(state, /** @type {*} */ (id), { matched: [] })).toBe(false);
    expect(state.size).toBe(0);
  });

  // 🛑 A NON-OBJECT IS NEVER STORED. Handing back something a caller would then
  //    read `.matched` off is how a memo turns into a silent wrong answer.
  test.each([
    ['null', null],
    ['undefined', undefined],
    ['a string', 'acc'],
    ['a number', 3],
  ])('remember of %s ⇒ false, nothing stored', (_label, acc) => {
    const state = createState();
    expect(remember(state, 'inv-1', /** @type {*} */ (acc))).toBe(false);
    expect(state.size).toBe(0);
    expect(lookup(state, 'inv-1')).toBe(null);
  });

  // ── EVICTION: the table is BOUNDED. An entry holds a whole accumulator, so
  //    an unbounded table is a leak in a process meant to run for months.
  test('the table never exceeds its ceiling', () => {
    const state = createState();
    for (let i = 0; i < 10; i += 1) remember(state, 'inv-' + i, { matched: [i] }, 4);
    expect(state.size).toBe(4);
  });

  test('eviction sacrifices the OLDEST action, never the newest', () => {
    const state = createState();
    remember(state, 'old', { matched: ['old'] }, 2);
    remember(state, 'mid', { matched: ['mid'] }, 2);
    remember(state, 'new', { matched: ['new'] }, 2);
    expect(lookup(state, 'old')).toBe(null);
    expect(lookup(state, 'new')).not.toBe(null);
  });

  // 🔑 THE LRU RE-INSERT, and it is not decoration: an action still receiving
  //    frames must never be the one an eviction sacrifices — that would make
  //    the LONGEST actions, the ones this module exists for, pay the most.
  test('reading an action makes it young again', () => {
    const state = createState();
    remember(state, 'a', { matched: ['a'] }, 2);
    remember(state, 'b', { matched: ['b'] }, 2);
    lookup(state, 'a'); // `a` is used again ⇒ it must survive the next eviction
    remember(state, 'c', { matched: ['c'] }, 2);
    expect(lookup(state, 'a')).not.toBe(null);
    expect(lookup(state, 'b')).toBe(null);
  });

  test('re-remembering an action does not duplicate it', () => {
    const state = createState();
    remember(state, 'inv-1', { matched: ['first'] });
    remember(state, 'inv-1', { matched: ['second'] });
    expect(state.size).toBe(1);
    expect(lookup(state, 'inv-1')).toEqual({ matched: ['second'] });
  });

  // ── The ceiling ARGUMENT: only a positive integer overrides the default.
  test.each([
    ['zero', 0],
    ['a negative number', -3],
    ['a fractional number', 2.5],
    ['a string', '2'],
    ['undefined', undefined],
  ])('a ceiling of %s falls back to the declared default', (_label, cap) => {
    const state = createState();
    for (let i = 0; i < 5; i += 1) {
      remember(state, 'inv-' + i, { matched: [i] }, /** @type {*} */ (cap));
    }
    // 5 entries is far below the default ceiling ⇒ nothing was evicted.
    expect(state.size).toBe(5);
  });

  // ⚠️ CONTRACT VALUE WRITTEN HARDCODED — never derived from the module, which
  //    would demonstrate `x === x` and let its mutant live.
  test('the declared ceiling is 64', () => {
    expect(MAX_INVOCATIONS).toBe(64);
  });

  test('the default ceiling really bounds the table', () => {
    const state = createState();
    for (let i = 0; i < 70; i += 1) remember(state, 'inv-' + i, { matched: [i] });
    expect(state.size).toBe(64);
  });

  // ── THE CHARACTER CEILING (2026-11-26). A COUNT NEVER BOUNDS A SIZE: one
  //    real accumulator holds the WHOLE parsed corpus (3,279 bodies, 4.54 M
  //    characters, 8.5 MB of heap measured on the live daemon), so 64 of them
  //    were ~550 MB the production daemon kept for ever.
  test('the declared character ceiling is 32 Mi', () => {
    expect(MAX_BODY_CHARS).toBe(33554432);
  });

  test('heavy accumulators are bounded by CHARACTERS, not only by count', () => {
    const state = createState();
    for (let i = 0; i < 10; i += 1) {
      remember(state, 'inv-' + i, { bodies: { a: 'x'.repeat(10) } }, 64, 25);
    }
    // 2 × 10 = 20 ≤ 25, a third would make 30 > 25.
    expect(state.size).toBe(2);
    expect(lookup(state, 'inv-9')).not.toBe(null);
    expect(lookup(state, 'inv-8')).not.toBe(null);
    expect(lookup(state, 'inv-7')).toBe(null);
  });

  test('every string body of an accumulator counts towards its weight', () => {
    const state = createState();
    remember(state, 'a', { bodies: { d1: 'x'.repeat(6), d2: 'y'.repeat(6) } }, 64, 20);
    remember(state, 'b', { bodies: { d1: 'x'.repeat(6), d2: 'y'.repeat(6) } }, 64, 20);
    // 12 + 12 = 24 > 20 ⇒ `a` goes; counting one body only would keep both.
    expect(lookup(state, 'a')).toBe(null);
    expect(lookup(state, 'b')).not.toBe(null);
  });

  test('a total exactly AT the ceiling is kept', () => {
    const state = createState();
    remember(state, 'a', { bodies: { d: 'x'.repeat(10) } }, 64, 20);
    remember(state, 'b', { bodies: { d: 'x'.repeat(10) } }, 64, 20);
    expect(state.size).toBe(2);
  });

  test('the YOUNGEST accumulator is never evicted, even alone above the ceiling', () => {
    const state = createState();
    const acc = { bodies: { d: 'x'.repeat(100) } };
    remember(state, 'huge', acc, 64, 10);
    expect(lookup(state, 'huge')).toBe(acc);
  });

  test('re-remembering an action replaces its weight, never adds to it', () => {
    const state = createState();
    remember(state, 'a', { bodies: { d: 'x'.repeat(10) } }, 64, 25);
    remember(state, 'a', { bodies: { d: 'x'.repeat(10) } }, 64, 25);
    remember(state, 'b', { bodies: { d: 'x'.repeat(10) } }, 64, 25);
    expect(state.size).toBe(2);
  });

  test.each([
    ['no bodies at all', {}],
    ['bodies that is not an object', { bodies: 'xxxxxxxxxxxxxxxxxxxx' }],
    ['bodies that is null', { bodies: null }],
    ['non-string body values', { bodies: { a: 12345678901, b: ['xxxxxxxxxxxx'] } }],
  ])('an accumulator with %s weighs nothing', (_label, acc) => {
    const state = createState();
    remember(state, 'a', /** @type {*} */ (acc), 64, 5);
    remember(state, 'b', /** @type {*} */ ({ ...acc }), 64, 5);
    expect(state.size).toBe(2);
  });

  // 🛑 A value WITH a numeric `length` that is not a string must still weigh 0:
  //    counting it would evict on a weight no corpus text carries.
  test('a non-string body carrying a length weighs nothing', () => {
    const state = createState();
    remember(state, 'a', { bodies: { d: { length: 100 }, e: 'xx' } }, 64, 10);
    remember(state, 'b', { bodies: { d: { length: 100 }, e: 'xx' } }, 64, 10);
    expect(state.size).toBe(2);
  });

  test.each([
    ['zero', 0],
    ['a negative number', -3],
    ['a fractional number', 2.5],
    ['a string', '20'],
  ])('a character ceiling of %s falls back to the declared default', (_label, cap) => {
    const state = createState();
    for (let i = 0; i < 5; i += 1) {
      remember(state, 'inv-' + i, { bodies: { d: 'x'.repeat(10) } }, 64, /** @type {*} */ (cap));
    }
    expect(state.size).toBe(5);
  });

  test('the default character ceiling really bounds the table', () => {
    const state = createState();
    const body = 'x'.repeat(5 * 1024 * 1024);
    for (let i = 0; i < 10; i += 1) remember(state, 'inv-' + i, { bodies: { d: body } });
    // 6 × 5 Mi = 30 Mi ≤ 32 Mi, a seventh would make 35 Mi.
    expect(state.size).toBe(6);
  });

  test('a fresh table is empty and is a Map', () => {
    const state = createState();
    expect(state instanceof Map).toBe(true);
    expect(state.size).toBe(0);
  });
});

// ═══════════════════════════════════════════════════════════════════════
// THE CHAIN — the unit cells above prove the LOGIC; only this proves the
// WIRING, and the wiring is what breaks (`test-copie-l-appelant.md`).
// 🛑 THE THUNK BELOW IS COPIED FROM `src/hooks/http-server.js`, NOT INVENTED.
//    A fabricated caller proves only what its author already believed — the
//    class that cost a whole session here on 2026-09-13.
// ═══════════════════════════════════════════════════════════════════════
describe('collect-scope — driven through the REAL pretool-core', () => {
  // ⚠️ SA PROPRE BORNE, ET ELLE EST GÉNÉREUSE PAR NÉCESSITÉ (2026-09-20).
  //    Cette cellule pilote 32 TRAMES du VRAI `pretool-core` sur un vrai
  //    corpus ; la voie rapide borne à 5 s, ce qui est juste pour 105 suites en
  //    mémoire et FAUX pour celle-ci. Mesuré : verte SEULE, rouge dès que la
  //    machine respire — une cellule au bord de sa ligne bascule, puis finit
  //    désarmée. 🛑 On n'élargit PAS la borne de la voie : ce serait faire
  //    attendre 30 s à une suite bloquée qui doit échouer en 5.
  test('32 frames, ONE collection, output identical to the byte', async () => {
    const [{ run }, { createMemoryStore }, { collectAll }, nodeModule, fs] = await Promise.all([
      import('../src/pretool-core.js'),
      import('../src/memory-store.js'),
      import('../src/collect-core.js'),
      import('node:module'),
      import('node:fs'),
    ]);
    // 🔑 THE RESIDENT CORPUS, ARMED EXACTLY AS THE DAEMON ARMS IT (2026-11-26) —
    //    copied from `http-server.js` `main`, never invented. Without it the
    //    half WITHOUT the memo walked the disk 32 times: MEASURED 1.6 s per cold
    //    collection on a 3,279-document corpus, 52 s against this cell's 30 s
    //    bound, red for a reason the daemon never meets (warm: ~75 ms). The
    //    bound stays; the cell now measures the caller it claims to copy.
    // ⚠️ ARMED IN THIS CELL ONLY, and released by `onTestFinished`: the cache is
    //    module state, and every other cell of this process must keep walking
    //    the disk (`corpus-cache.md`: off by default keeps the differentials honest).
    // ⚠️ THROUGH `createRequire`, NEVER `import()`: the engine reaches `corpus.js` by
    //    `require`, and an `import()` here MEASURED a second module instance whose
    //    cache the engine never sees (still 50 s, 2026-11-26).
    const corpus = nodeModule.createRequire(import.meta.url)('../src/corpus.js');
    corpus.enableCache((dir, cb) => fs.default.watch(dir, { persistent: false }, cb));
    onTestFinished(() => corpus.disableCache());

    const data = {
      session_id: 'collect-scope-chain',
      tool_name: 'Bash',
      // 🔴 NAMES A DOCUMENTED FILE, ON PURPOSE (2026-11-26). It was
      //    `node tools/doctor.js`, which no document of the fleet corpus matches:
      //    MEASURED, the engine emitted NOTHING on any frame, so this cell took
      //    its "no corpus" exit on a machine holding 3,279 documents and stayed
      //    green with the memo sabotaged (`lookup` forced to null).
      tool_input: { command: 'cat src/collect-scope-pure.js' },
      tool_use_id: 'inv-chain',
    };
    const drive = (options) => {
      const out = [];
      for (let k = 1; k <= 32; k += 1) {
        run(data, (d, doc, msg) => out.push(`${k}:${d}:${(doc || '').length}:${msg || ''}`), {
          store: createMemoryStore(),
          ...options,
          frame: k,
          nbFrames: 32,
          invocationId: data.tool_use_id,
        });
      }
      return out;
    };

    // ⚠️ ONE store for the whole action, exactly like the daemon: a fresh store
    //    per frame would re-deliver every `once` and compare two fictions.
    const store = createMemoryStore();
    const withoutMemo = drive({ store });

    const cache = createState();
    let realCollections = 0;
    let corpusDocs = 0;
    const store2 = createMemoryStore();
    const withMemo = drive({
      store: store2,
      // ── copied from `runFn(data, capture, { … })` in http-server.js ──
      collect: (cfg, pl) => {
        const memo = lookup(cache, data.tool_use_id);
        if (memo !== null) return memo;
        realCollections += 1;
        const fresh = collectAll(cfg, pl);
        corpusDocs = Object.keys(fresh.bodies).length;
        remember(cache, data.tool_use_id, fresh);
        return fresh;
      },
    });

    // 🛑 ANTI-VACUITY: with no corpus on disk both runs emit nothing and the
    //    equality below would hold while measuring NOTHING. The fleet's docs
    //    are gitignored, so a clean clone legitimately has none — that is a
    //    NAMED skip, never a quiet green.
    //    🛑 THE SKIP IS DECIDED BY THE CORPUS, NEVER BY THE OUTPUT: "nothing was
    //    delivered" also describes a payload no document matches, and that is
    //    exactly how this cell measured nothing for weeks (2026-11-26).
    const delivered = withoutMemo.reduce((n, line) => n + Number(line.split(':')[2]), 0);
    expect(realCollections).toBeGreaterThan(0);
    if (corpusDocs === 0) {
      return; // UNMEASURED: no corpus reachable from this checkout.
    }
    expect(delivered).toBeGreaterThan(0);

    expect(withMemo).toEqual(withoutMemo);
    expect(realCollections).toBe(1);
  }, 30000);
});
