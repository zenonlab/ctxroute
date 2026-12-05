---
rules: [{"pattern":"lib-pure.property.test.js","scope":["ctxroute"],"rank":358},{"pattern":"lib-pure.js","scope":["ctxroute"],"rank":363},{"pattern":"lib-pure.test.js","scope":["ctxroute"],"rank":364}]
mode: smart
threshold: 30
rank: 358
---
# lib-pure.js — invariants (1/3)
⚠️ NEVER import fs/path/child_process/process.env here — that is the WHOLE point of the file (Stryker-mutable without I/O noise). A broken import like that must be blocked in CI by `.dependency-cruiser.json` (rule `lib-pure-must-stay-pure`).
Any function added here MUST be pure (same inputs ⇒ same outputs, zero side effects) and tested directly in `lib-pure.test.js` (not via spawn).
Before "protecting" a case with an `if` guard, check it is not already covered by native JS coercion (regex `.exec()` already coerces falsy values) — a redundant guard = an equivalent Stryker mutant, to be avoided by construction rather than accepted. Write the TESTABLE form: `Math.max(1, v)` and not `v >= 1 ? v : 1` (at v = 1 the branches coincide ⇒ unkillable comparator) — cf. `parsePaquetArgs`.
`docCandidatePaths()` returns CANDIDATES (computed paths), never a disk read — the I/O shell filters those that really exist. ⚠️ This line cited `legacy-mcp-inject.js` as "the caller" (fixed 2026-08-09): it has been UNWIRED since 07-17. **13 modules consume lib-pure** — the blast radius of a change here is the WHOLE stack, not one file.
⚠️ Stryker runs ONLY the DETERMINISTIC suites (`lib-pure.test.js`, `sources-file.test.js`, `frontmatter.test.js`) — NEVER the property tests: an invariant covered ONLY by `lib-pure.property.test.js` lets its mutants survive. Any guard added here → a deterministic case in `lib-pure.test.js` TOO (the property test hunts the unknown, the case locks the known). New pure module ⇒ add it to `mutate` AND to the `include` of `vitest.stryker.config.mjs` (cf. `quality-configs.md`).
More of this doc arrives when a gesture names its subject: `lib-pure-part2.md` to `lib-pure-part3.md`.
