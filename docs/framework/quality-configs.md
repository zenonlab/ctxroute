---
match: [stryker.conf.json, .dependency-cruiser.json, .jscpd.json]
scope: [ctxroute]
mode: smart
threshold: 30
rank: 370
---
# stryker.conf.json / .dependency-cruiser.json / .jscpd.json — invariants (1/3)
⚠️ `stryker.conf.json` mutates ALL PURE modules: `lib-pure.js` + `sources/file.js` + `frontmatter.js` (their purity is guaranteed by the dependency-cruiser gates). NEVER the I/O files — equivalent mutants guaranteed. New pure module ⇒ add it to `mutate` **AND** to the `include` of `vitest.stryker.config.mjs` (the ONLY suites launched by Stryker — vitest perTest runner since 2026-07-16, commandRunner BANNED, anti-return gate in mutation-workflow-gate.test.js); a mutated file without its suite = misleading massacre (mutants "surviving" for lack of a LAUNCHED test, not a missing one).
⚠️ Break 99, **ratchet NEVER lowered**. Do not raise it to the exact score either: the margin is deliberate.
⚠️ `timeoutMS: 60000` = THE ROOT CAUSE of "the local score lies" (fixed 2026-07-15). Without it, Stryker default ~12s ⇒ loaded machine ⇒ a normal run expires ⇒ Stryker counts the EXPIRED one as KILLED ⇒ INFLATED score (measured: **100% local with 411 timeouts and 0.17 test/mutant** = almost nothing was executed). Since the fix: **local 99.33% = CI 99.33%, 0 timeout on both sides**. NEVER lower it to "speed things up": that reintroduces the silent lie, and a false score is worse than no score.
⚠️ Suspicious local score (timeouts > 0, or "X tests per mutant" < 1) ⇒ the run proves NOTHING, whatever the displayed figure. Read these 2 lines BEFORE the score.
CI remains FASTER (4 min vs 12 min on a loaded machine): the normal loop is "push → read the CI". Local is now TRUE, not faster.
More of this doc arrives when a gesture names its subject: `quality-configs-part2.md` to `quality-configs-part3.md`.
