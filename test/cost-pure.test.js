// `cost`: the pure reading, and what the gate does with it.
import { test } from 'vitest';
import assert from 'node:assert/strict';
import costPure from '../src/cost-pure.js';
import gate from '../src/gate.js';

const { formError, total, crossed, watched, report, delivers } = costPure;

test('delivers is true only when a doc above its level is really in the delivery', () => {
  assert.equal(delivers(['a', 'b'], ['b']), true);
  assert.equal(delivers(['a'], ['b']), false);
  assert.equal(delivers([], ['b']), false);
  assert.equal(delivers(['a'], []), false);
});

test('formError accepts each level, alone or together', () => {
  assert.equal(formError({ gesture: 1 }), null);
  assert.equal(formError({ session: 40000 }), null);
  assert.equal(formError({ gesture: 2, session: 3 }), null);
});

test('formError refuses what says nothing or cannot be compared', () => {
  for (const v of ['x', 5, null, undefined, [], { other: 1 }, { gesture: 1, other: 1 }, {}, { gesture: 0 }, { gesture: -1 }, { gesture: 1.5 }, { gesture: '3' }, { session: 1, gesture: 0 }]) {
    assert.notEqual(formError(v), null, JSON.stringify(v));
  }
});

test('total adds the size of every doc', () => {
  assert.equal(total([], () => 9), 0);
  assert.equal(total(['a', 'b'], (d) => (d === 'a' ? 2 : 3)), 5);
});

test('a level is crossed strictly above it, by any declared level', () => {
  const r = { gesture: 10, session: 20 };
  assert.equal(crossed({ gesture: 10 }, r), false);
  assert.equal(crossed({ gesture: 9 }, r), true);
  assert.equal(crossed({ session: 20 }, r), false);
  assert.equal(crossed({ session: 19 }, r), true);
  assert.equal(crossed({ gesture: 99, session: 19 }, r), true);
  assert.equal(crossed({ gesture: 9, session: 99 }, r), true);
  assert.equal(crossed({}, r), false);
});

test('watched is true only when a doc or a category declares the word', () => {
  assert.equal(watched({}, {}), false);
  assert.equal(watched({}, { a: { mode: 'dumb' }, b: null }), false);
  assert.equal(watched({ defaults: { file: { mode: 'dumb' } } }, {}), false);
  assert.equal(watched({}, { a: { cost: { gesture: 1 } } }), true);
  assert.equal(watched({ defaults: { file: { cost: { gesture: 1 } } } }, {}), true);
  assert.equal(watched(undefined, {}), false);
  // 2026-12-03: the GLOBAL stage is read under its own key (`defaultGap`/`defaultTiers`), never
  //    under the word's name — `{gap: …}` at the root of the config is no stage at all.
  assert.equal(watched({ defaultGap: { chars: 1 } }, {}), true);
  assert.equal(watched({ defaultTiers: [{ share: '50%', mode: 'once' }] }, {}), true);
  assert.equal(watched({ gap: { chars: 1 } }, {}), false);
});

test('activeTier: the HIGHEST share the context reached rules; none below, none with an unknown share', () => {
  const tiers = [{ share: '80%', mode: 'once' }, { share: '40%', threshold: 30 }, { share: '60%', threshold: 60 }];
  assert.equal(costPure.activeTier(tiers, 39.9), null);
  assert.deepEqual(costPure.activeTier(tiers, 40), { share: '40%', threshold: 30 });
  assert.deepEqual(costPure.activeTier(tiers, 79), { share: '60%', threshold: 60 });
  assert.deepEqual(costPure.activeTier(tiers, 100), { share: '80%', mode: 'once' });
  assert.equal(costPure.activeTier(tiers, null), null);
  assert.equal(costPure.activeTier(null, 90), null);
});

test('report names the numbers and the three heaviest docs, heaviest first', () => {
  const sizes = { a: 1, b: 40, c: 7, d: 12 };
  const labels = { a: 'A', b: 'B', c: 'C', d: 'D' };
  const docs = ['a', 'b', 'c', 'd'];
  assert.equal(
    report({ gesture: 60, session: 90 }, docs, (d) => sizes[d], labels),
    '[cost: this action 60 c, since the last compaction 90 c, heaviest: B 40 c, D 12 c, C 7 c]',
  );
  assert.deepEqual(docs, ['a', 'b', 'c', 'd'], 'the caller\'s list is never reordered');
});

// ── the gate ─────────────────────────────────────────────────────────────
const meter = (session) => ({ size: (d) => (d === 'big' ? 50 : 1000), session });
const decls = (level) => ({ big: { mode: 'dumb' }, watcher: { mode: 'dumb', cost: level } });
const decide = (level, session, after) => gate.decide({}, decls(level), ['big', 'watcher'], {}, 0, { big: 'file', watcher: 'file' }, 'Edit', undefined, after, meter(session));

test('without any watcher the result carries no reading (parity)', () => {
  const r = gate.decide({}, { big: { mode: 'dumb' } }, ['big'], {}, 0, { big: 'file' }, 'Edit');
  assert.equal('meter' in r, false);
  assert.deepEqual(r.inject, ['big']);
});

test('below its level a watcher stays out and everything else is delivered', () => {
  const r = decide({ gesture: 50 }, 0);
  assert.deepEqual(r.inject, ['big']);
  assert.deepEqual(r.meter, { gesture: 50, session: 50, awake: [] });
});

test('above its level a watcher joins, and nothing else changes', () => {
  const r = decide({ gesture: 49 }, 0);
  assert.deepEqual(r.inject, ['big', 'watcher']);
  assert.deepEqual(r.meter, { gesture: 50, session: 50, awake: ['watcher'] });
});

test('the session level adds what the context already received', () => {
  assert.deepEqual(decide({ session: 100 }, 50).inject, ['big']);
  assert.deepEqual(decide({ session: 100 }, 51).inject, ['big', 'watcher']);
});

test('a watcher\'s own size is never part of the volume', () => {
  assert.equal(decide({ gesture: 49 }, 0).meter.gesture, 50);
});

test('without a meter every watcher stays below and the delivery is untouched', () => {
  const r = gate.decide({}, decls({ gesture: 1 }), ['big', 'watcher'], {}, 0, { big: 'file', watcher: 'file' }, 'Edit');
  assert.deepEqual(r.inject, ['big']);
  assert.deepEqual(r.meter, { gesture: 0, session: 0, awake: [] });
});

test('after the answer nothing watches', () => {
  const r = decide({ gesture: 1 }, 0, { response: 'x' });
  assert.equal('meter' in r, false);
});

test('a category can declare the level for its docs', () => {
  const config = { defaults: { file: { cost: { gesture: 49 } } } };
  assert.deepEqual(gate.costForDoc(config, {}, 'file'), { gesture: 49 });
  assert.equal(gate.costForDoc(config, {}, 'mcp'), null);
});

// 2026-12-03 (§ O, point ⑤): a word declared where the action does not collect it still arms the count.
test('watched also sees the skill entries of the config and the global stage, for every volume word', () => {
  assert.equal(watched({ skills: { s: { match: 'x' } } }, {}), false);
  assert.equal(watched({ skills: { s: { cost: { session: 1 } } } }, {}), true);
  assert.equal(watched({ skills: { s: null } }, {}), false);
  const globalKey = { gap: 'defaultGap', tiers: 'defaultTiers' };
  for (const word of ['gap', 'tiers']) {
    assert.equal(watched({}, { a: { [word]: 1 } }), true, word);
    assert.equal(watched({ [globalKey[word]]: 1 }, {}), true, word);
    assert.equal(watched({ defaults: { mcp: { [word]: 1 } } }, {}), true, word);
  }
  assert.equal(watched({ mode: 'dumb' }, {}), false);
  assert.deepEqual(costPure.VOLUME_WORDS(), ['cost', 'gap', 'tiers']);
});

// 2026-12-03 (§ O): `share` — a percentage of the compaction window, inert while the window is unknown.
test('share: one notation "N%", 0 < N <= 100, and an unknown window crosses nothing', () => {
  assert.equal(costPure.percent('30%'), 30);
  assert.equal(costPure.percent('12.5%'), 12.5);
  assert.equal(costPure.percent('100%'), 100);
  for (const bad of ['0%', '101%', '30', 30, '-5%', ' 30%', '30 %', '.5%', null, undefined]) assert.equal(costPure.percent(bad), null, String(bad));
  assert.equal(formError({ share: '30%' }), null);
  assert.match(formError({ share: '0%' }), /`share` must be a percentage/);
  assert.match(formError({ share: 30 }), /`share` must be a percentage/);
  assert.equal(formError({ gesture: 1, share: '1%' }), null);
  assert.equal(costPure.shareOf(50, 200), 25);
  assert.equal(costPure.shareOf(50, 0), null);
  assert.equal(costPure.shareOf(50, null), null);
  assert.equal(costPure.shareOf(50, undefined), null);
  assert.equal(crossed({ share: '25%' }, { gesture: 0, session: 50, share: 25.0001 }), true);
  assert.equal(crossed({ share: '25%' }, { gesture: 0, session: 50, share: 25 }), false);
  assert.equal(crossed({ share: '25%' }, { gesture: 0, session: 50, share: null }), false);
  assert.equal(crossed({ share: '25%' }, { gesture: 0, session: 50 }), false);
  assert.match(report({ gesture: 1, session: 50, share: 25.9 }, [], () => 0, {}), /since the last compaction 50 c \(25% of the compaction window\), heaviest/);
  assert.doesNotMatch(report({ gesture: 1, session: 50, share: null }, [], () => 0, {}), /window/);
});

// ── `gap` (2026-12-03, § O): a re-delivery also waits for a distance in VOLUME ──
test('gapFormError accepts chars and/or share, refuses everything else by name', () => {
  const { gapFormError } = costPure;
  assert.equal(gapFormError({ chars: 20000 }), null);
  assert.equal(gapFormError({ share: '5%' }), null);
  assert.equal(gapFormError({ chars: 1, share: '100%' }), null);
  assert.match(gapFormError([]), /INLINE JSON object/);
  assert.match(gapFormError('x'), /INLINE JSON object/);
  assert.match(gapFormError({}), /empty gap/);
  assert.match(gapFormError({ tool: 3 }), /unknown key\(s\) tool/);
  assert.match(gapFormError({ chars: 0 }), /whole number/);
  assert.match(gapFormError({ chars: 1.5 }), /whole number/);
  assert.match(gapFormError({ share: '0%' }), /"N%"/);
  assert.match(gapFormError({ share: 5 }), /"N%"/);
});

test('gapMet: every declared distance must be covered; an unknown window never withholds', () => {
  const { gapMet } = costPure;
  assert.equal(gapMet(null, 0, null), true);
  assert.equal(gapMet({ chars: 100 }, 99, null), false);
  assert.equal(gapMet({ chars: 100 }, 100, null), true);
  assert.equal(gapMet({ share: '10%' }, 99, 1000), false);
  assert.equal(gapMet({ share: '10%' }, 100, 1000), true);
  assert.equal(gapMet({ share: '10%' }, 0, null), true);
  assert.equal(gapMet({ chars: 100, share: '10%' }, 150, 2000), false);
  assert.equal(gapMet({ chars: 100, share: '10%' }, 200, 2000), true);
});
