---
match: [vitest-projects.mjs, vitest-projects-gate.test.js, vitest.config.mjs]
scope: [ctxroute]
mode: smart
rank: 512
---
# vitest `projects` — TWO LANES, and the friction can no longer come back (2026-08-15) (1/3)
🔴 **A RELAPSE, AND THAT IS THE POINT.** Test friction had already been "fixed" in July — by an INSTRUCTION ("target the relevant suite"). It gave way: the agent reran **212 s** of the full suite for a ONE-line fix, **twice in a row**. *An instruction depends on vigilance, so it always ends up giving way.* The suite grows with every work item (74 files) and **nothing bounded that growth** — the disk doctrine, applied to TIME.
📐 **THE MEASUREMENT THAT DECIDES**: `import 274 s` for `tests 188 s` ⇒ **the cost is starting environments, not the assertions**. Result: **212 s → 1.4 s** (42 suites, 872 tests) on the fast lane. The full lane: 69 suites, 1,209 tests.
🔑 **`npm run t -- <file>` = THE DEFAULT COMMAND WHILE WORKING (1.3 s).** Vitest computes, through the module graph, WHICH suites cover the modified file (`vitest related`). 🔴 **THAT IS THE ROOT CAUSE OF THE FRICTION, settled on 2026-08-15**: I reran everything because **I did not know which test covered my edit** — ignorance of coverage disguised as prudence. The tool knows the map; I do not. ⇒ **NEVER run a suite wider than the file touched**, and after a RED, rerun **the red file**, never the whole set.
- **`npm test`** = fast lane (**1.4 s**, 42 suites) — at every edit · **`npm run test:all`** = EVERYTHING (69 suites) — **LOCALLY, at the end of a work item and before any commit** · `npm run test:int` = the heavy lane alone · `npm run test:lanes` = who is in which lane, without running a test.
More of this doc arrives when a gesture names its subject: `vitest-projects-part2.md` to `vitest-projects-part3.md`.
