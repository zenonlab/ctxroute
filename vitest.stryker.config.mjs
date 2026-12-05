// â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•
// vitest â€” config DEDICATED TO STRYKER (stryker.conf.json â†’ vitest.configFile).
// âš ï¸ Includes ONLY the DETERMINISTIC suites covering the mutated modules.
//    - NEVER the property tests (slow, non-deterministic: one flaky run
//      per mutant = a score that lies) â€” their invariant MUST have its
//      deterministic case in one of the suites below (cf lib-pure.md).
//    - NEVER the spawning suites (doctor/integration/lint-corpus/lock):
//      they do not cover the pure in-process modules; they would only
//      inflate the initial dry run.
// âš ï¸ New mutated pure module â‡’ its deterministic suite is added HERE (and the
//    mutation-workflow-gate.test.js gate checks the mirror with mutation.yml).
// â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•â•

import { defineConfig } from 'vitest/config';

export default defineConfig({
  test: {
    // 🛑 Every test file gets a state directory of its own unless it sets one:
    //    failures provoked on purpose must never reach the operator's journals.
    setupFiles: ["./test/isolate-state.setup.mjs"],
    include: [
      // ⚠️ The OS units renderer (2026-09-19): deterministic, hermetic, and the
      //    ONLY suite covering `service/render-units-pure.js`. Absent here its
      //    mutants sit at NoCoverage while the module looks mutated — and that
      //    module DECIDES what a supervisor binds, so an unmeasured mutant there
      //    is a listening address nobody proved.
      // ⚠️ The category store (Phase 1 of `category`, 2026-09-22): deterministic,
      //    hermetic, and the ONLY suite covering `src/category-store-pure.js`.
      //    Absent here its mutants sit at NoCoverage while the module looks mutated.
      'test/category-store-pure.test.js',
      // ⚠️ WHO is acting (2026-10-07): the meaning of a `category` declaration and the identity
      //    derived from the payload. Its own unit suite, plus the cadence differential that
      //    confronts it through `gate.js` with an independent model.
      'test/category-pure.test.js',
      // ⚠️ The answer reader of `response` (2026-09-23): the ONLY unit suite covering
      //    `src/response-pure.js` (the cadence differential covers it through `gate.js`).
      'test/response-pure.test.js',
      // ⚠️ The volume reading of `cost` (2026-11-09): its form, its levels, its line, and what the
      //    gate does with it. The cadence differential confronts it with an independent model.
      'test/cost-pure.test.js',
      // ⚠️ The mutation scope (2026-09-23): the ONLY suite covering
      //    `src/mutation-scope-pure.js`, which decides what CI watches and what the purity rule refuses.
      'test/mutation-scope-pure.test.js',
      'test/render-units-pure.test.js',
      // ⚠️ The invocation snapshot (2026-09-19): deterministic, hermetic, and the
      //    ONLY suite covering `src/invocation-snapshot-pure.js`. Absent here its
      //    mutants sit at NoCoverage while the module looks mutated - and that module
      //    decides what a restarted daemon adopts back into its arrival counters.
      'test/invocation-snapshot-pure.test.js',
      'test/harness-conformance.test.js',
      'test/wrap-up-pure.test.js',
    'test/differential-normalize.test.js',
    'test/corpus-cache.test.js',
      // ⚠️ The badge label (2026-09-13): deterministic, hermetic, and the ONLY
      //    suite covering `src/badge-label-pure.js`. Absent here its mutants sit
      //    at NoCoverage while the module looks mutated.
      'test/badge-label.test.js',
      'test/deps-criticality-pure.test.js',
      'test/lib-pure.test.js',
      'test/canary.test.js',
      // âš ï¸ The stale-code verdict (2026-08-24): deterministic, hermetic, and the
      //    ONLY suite covering `src/stale-code-pure.js`. Absent here its mutants sit
      //    at NoCoverage while the module looks mutated.
      'test/stale-code-pure.test.js',
      // âš ï¸ English-only COMMIT gate: deterministic suite covering src/commit-msg-lang.js.
      'test/commit-msg-lang.test.js',
      // âš ï¸ Anti-leak COMMIT gate (2026-08-27): deterministic suite covering
      //    src/commit-msg-leak.js. Absent from this list its mutants sit at
      //    NoCoverage while the module looks measured.
      'test/commit-msg-leak.test.js',
      // âš ï¸ English-only IDENTIFIER gate. `foreign-identifier-gate.test.js` spawns `git`
      //    and `ast-grep`, so it never enters this runner: only the PURE verdict is
      //    mutated, and this is the suite that kills its mutants. It was MISSING from
      //    this list while `src/foreign-identifier-pure.js` sat in `mutate` and in
      //    `mutation.yml` â€” measured 2026-08-25: the module was mutated and measured by
      //    NOTHING, the exact "misleading massacre" the header above warns about, and
      //    no gate could see it because the two mirror checks only compared
      //    stryker.conf.json and mutation.yml to each other.
      'test/foreign-identifier-pure.test.js',
      // The four route names of our own wire protocol (2026-08-25): the ONLY
      // suite covering `src/protocol-routes-pure.js`. Absent here its mutants
      // would sit at NoCoverage while the module looks measured â€” the exact hole
      // `foreign-identifier-pure.js` fell into the day before.
      'test/protocol-routes-pure.test.js',
      // Which content index a connecting HTTP frame receives (2026-08-29): the
      // ONLY suite covering `src/frame-sequencer-pure.js`. Same reasoning as the
      // protocol-routes suite above â€” absent here, its mutants sit at
      // NoCoverage while the module looks measured.
      'test/frame-sequencer-pure.test.js',
      'test/delivery-notice-pure.test.js',
      'test/freshness-scope.test.js',
      'test/collect-scope.test.js',
      'test/split-scope.test.js',
      'test/worker-pool-pure.test.js',
      'test/lifecycle-pure.test.js',
      'test/state-owner-thread.test.js',
      'test/carryover-pure.test.js',
      'test/sources-file.test.js',
      // âš ï¸ `keys` operator (19/08/2026): DETERMINISTIC suite covering sources/file.js.
      //    Absent from this list its cases exist but Stryker never runs them â‡’ the
      //    operator's branches sit at NoCoverage while the fleet suite is green â€”
      //    a module believed mutated and measured on nothing (62 survivors, measured).
      'test/keys-operator.test.js',
      'test/operator-consumption-gate.test.js',
      'test/observable-reach-gate.test.js',
      // âš ï¸ The judge of `language-spec.js` is the EXHAUSTIVE differential: a mutant
      //    of the spec must be killed by the confrontation with the engine. It is
      //    deterministic (total enumeration, zero randomness) â€” it belongs here.
      'test/spec-differential.test.js',
      'test/sources-tool.test.js',
      'test/sources-mcp.test.js',
      'test/sources-session.test.js',
      'test/sources-skill.test.js',
      'test/frontmatter.test.js',
      'test/loader.test.js',
      'test/lint.test.js',
      'test/collisions.test.js',
      'test/gate.test.js',
      // âš ï¸ The cadence differential exercises `gate.js` â€” WHICH IS MUTATED â€” over 11,346
      //    exhaustive cases. Absent from this list, those cases exist and Stryker never
      //    runs them: the cascade/alternation/filter branches would be measured on
      //    nothing, exactly the trap `keys-operator.test.js` fell into (62 survivors).
      //    Deterministic (total enumeration, zero randomness) â€” it belongs here.
      'test/cadence-differential.test.js',
      'test/budget.test.js',
      'test/docfacts.test.js',
      // âš ï¸ DETERMINISTIC half only â€” the LAWS of the scanner live in the same file
      //    but fast-check is excluded from this runner; each law has its case here.
      'test/scope-reach-pure.test.js',
      'test/derived-observables.test.js',
      'test/temporal-budget-pure.test.js',
      // âš ï¸ The DETERMINISTIC half of the disk-writer gate. `disk-writers-gate.test.js`
      //    spawns `git` and `ast-grep`, so it never enters this runner; absent
      //    this line the verdict would be MUTATED and measured by NOTHING â€”
      //    exactly the "misleading massacre" the header above warns about.
      'test/disk-writers-pure.test.js',
      // âš ï¸ The DECISION half of the fleet's DEAD-MAN SWITCH. `doctor.test.js` spawns the real tool
      //    and never enters this runner; absent this line the split-brain, frame-coordinate and
      //    lane-coherence verdicts would be MUTATED and measured by NOTHING â€” a misleading
      //    massacre on the one judge that decides whether the framework is alive at all.
      'test/doctor-wiring-pure.test.js',
      // âš ï¸ The DETERMINISTIC half of the quadratic gate. `quadratic-gate.test.js`
      //    itself spawns `git` and `ast-grep`, so it never enters this runner:
      //    only the PURE verdict is mutated, and this is the suite that kills
      //    its mutants. Absent from this list, `quadratic-budget-pure.js` would
      //    be mutated and measured by NOTHING â€” a misleading massacre.
      'test/quadratic-budget-pure.test.js',
      // âš ï¸ The DETERMINISTIC half of the rendezvous gate (2026-08-25).
      //    `rendezvous-address-gate.test.js` spawns `git` and `ast-grep`, so it
      //    never enters this runner: only the PURE verdict is mutated, and this
      //    is the suite that kills its mutants. Absent from this list,
      //    `rendezvous-budget-pure.js` would be mutated and measured by NOTHING â€”
      //    the exact hollow green `mutation-workflow-gate` was extended to catch.
      'test/rendezvous-budget-pure.test.js',
      // âš ï¸ The DETERMINISTIC half of the state-entry-rebuild gate.
      //    `state-entry-rebuild-gate.test.js` itself spawns `git` and
      //    `ast-grep`, so it never enters this runner: only the PURE verdict is
      //    mutated, and this is the suite that kills its mutants. Absent from
      //    this list, `state-entry-rebuild-pure.js` would be mutated and
      //    measured by NOTHING â€” a misleading massacre.
      'test/state-entry-rebuild-pure.test.js',
      // âš ï¸ `memory-store.js` is the I/O shell and is NOT mutated; its DECISIONS
      //    live in `memory-store-pure.js`, which is â€” and this suite is what
      //    kills those mutants. Absent from this list, the LRU and the ceiling
      //    would be measured by nothing.
      'test/memory-store.test.js',
      // âš ï¸ `state-eviction.js` is the I/O shell (readdir/unlink) and is NOT mutated; the rule that
      //    decides WHAT disappears lives in `state-eviction-pure.js`, which is â€” and this is the
      //    deterministic suite that kills its mutants. Absent from this list, the age bound, the
      //    per-class ceilings and the matcher would be measured by NOTHING: exactly the "cleaner
      //    that selects nothing" the module exists to make impossible.
      'test/state-eviction-pure.test.js',
      // âš ï¸ The DETERMINISTIC half of `state-crdt-pure.js` â€” the lattice laws AND the
      //    zero-regression differential against `gate.decide` / `turn-core.bump` /
      //    `emission-core.emit`. The LAWS themselves are generated
      //    (`state-crdt-pure.property.test.js`) and fast-check never enters this
      //    runner: absent this line the module would be mutated and measured by
      //    NOTHING â€” a structure whose whole claim is "these writes commute",
      //    believed proven.
      'test/state-crdt-pure.test.js',
      // âš ï¸ The rendezvous address: a PURE function, deterministic, spawn-free.
      //    The behaviour under real processes lives in `state-daemon.test.js`,
      //    which spawns and therefore never enters this runner.
      'test/kernel-endpoint.test.js',
      // âš ï¸ The DRIFT GATE spawns and skips without a machine wiring, so it carries NO
      //    mutant. Only this in-process suite can kill them â€” absent, `wiring-plan.js`
      //    would be mutated and measured by NOTHING.
      'test/wiring-plan.test.js',
      // âš ï¸ The SPLICE half of the same module â€” the decision that removes
      //    declarations from the operator's settings.json. Absent from this
      //    list its cases exist and Stryker never runs them: ownership,
      //    block keying and entry writing would sit at NoCoverage while the
      //    fleet suite is green â€” a decision that DELETES configuration,
      //    believed mutated and measured by NOTHING.
      'test/wiring-plan-splice.test.js',
      // âš ï¸ The HARNESS DIALECT of a wiring â€” the decision that turns the neutral
      //    declaration list into the document a THIRD harness reads. Its own
      //    integration cell spawns the generator and therefore never enters this
      //    runner: absent from this list, `wiring-dialect.js` would be mutated and
      //    measured by NOTHING â€” a renderer that silently drops a field, believed
      //    covered.
      'test/wiring-dialect.test.js',
      // âš ï¸ `lifecycle-log.js` is the I/O shell (stat/rename/append) and is NOT
      //    mutated; the rules that decide WHEN the journal turns over and WHAT a
      //    record looks like live in `lifecycle-log-pure.js`, which is â€” and this
      //    is the deterministic suite that kills its mutants. Absent from this
      //    list, the ceiling and the closed event vocabulary would be mutated and
      //    measured by NOTHING: a bounded writer proven by nobody.
      'test/lifecycle-log-pure.test.js',
      // The journal setting, level, format and rotation plan (`log-pure.js`) and the
      // registry of journals (`log-journals-pure.js`), 2026-10-04 (K).
      'test/log-pure.test.js',
      'test/log-journals-pure.test.js',
      'test/backlog-ceiling-pure.test.js',
      'test/http2-preface-gate.test.js',
      // âš ï¸ The DETERMINISTIC half of the model-twin gate. `model-twin-gate.test.js` itself spawns
      //    `git`, so it never enters this runner: only the PURE detector and verdict are mutated,
      //    and this is the suite that kills their mutants. Absent from this list,
      //    `model-twin-pure.js` would be mutated and measured by NOTHING â€” a misleading massacre
      //    on the judge whose entire job is to keep the OTHER judges honest.
      'test/model-twin-pure.test.js',
      // âš ï¸ The DETERMINISTIC half of the declarable addresses (state, MCP docs,
      //    session docs, and the config's own launch argument).
      //    `test/declared-paths.test.js` mutates `process.env` and SPAWNS, so it
      //    belongs to the heavy lane and never enters this runner: only the PURE
      //    precedence is mutated, and this is the suite that kills its mutants.
      //    Absent from this list, an inverted order â€” the config beating
      //    `CTXROUTE_STATE_DIR` â€” would be measured by NOTHING, and every
      //    self-isolating suite would start writing into the REAL state.
      'test/declared-paths-pure.test.js',
      // ⚠️ The DECISION half of `tools/deploy.js` (2026-09-03): refuse/nothing/copy. Its shell
      //    spawns `git`/`npm`/`node`, so it never enters this runner; only the PURE plan is
      //    mutated, and this is the suite that kills its mutants. Absent from this list,
      //    `deploy-pure.js` would be mutated and measured by NOTHING — a reconciliation tool
      //    that silently ships the wrong plan, believed covered.
      'test/deploy-pure.test.js',
    ],
    exclude: ['**/node_modules/**'],
    // âš ï¸ A BOUND, not a wait (the repo's testTimeout doctrine): the exhaustive
    //    differential (~409k cases, ~2 s cold) runs here UNDER Stryker
    //    INSTRUMENTATION with 3 concurrent runners â€” measured 16/08/2026:
    //    dry run > 5,000 ms â‡’ vitest's default wall hit, ENTIRE run aborted,
    //    intermittently (it had passed an hour earlier). No test is slowed
    //    down: only whatever exceeds the bound is tolerated up to it.
    testTimeout: 30000,
    reporters: ['default'],
  },
});
