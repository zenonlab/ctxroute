---
match: wrap-up-pure.js
mode: smart
threshold: 30
---
# wrap-up-pure.js — the DECISION of the `wrapUp` option (EXPERIMENTAL, 2026-10-04) (1/2)
🔑 **What it decides**: is this end of turn DUE (fill ≥ `atPercent`, context not settled), which JUDGES cover the session (`judgesFor`, the SKILL matcher on the `cwd` AND on every file the session wrote), and — once they ran — REFUSE (`block`), RELEASE (bound reached) or SETTLE. Pure, mutated; the shells do every I/O.
🔑 **EACH JUDGE GETS THE FILES OF ITS PERIMETER** (contract v2, `touched: { files, complete }`): a written file is matched as an edit of it (path parameter handed by the shell, never named here), so a session started elsewhere still meets the judge of the project it wrote in. `touchedOf` reads ONLY an explicit `complete: true` as complete; `withTouched` stops at `MAX_TOUCHED` and says `complete: false` once, returns `null` when nothing changes (no disk write). IF you pass no path parameter, every judge gets `touched: null` — unknown, never an empty list.
🛑 **IT NEVER BLOCKS A COMPACTION.** Claude Code doc (read 2026-10-04): a blocked compaction "stops processing and asks you what to do" — a human in the loop. IF you add a compaction path here, you MUST NOT veto it; `wrap-up-wiring.test.js` runs every PreCompact consumer for real and reddens on a block.
🛑 **THE CORE READS ONE NORMALISED OBSERVATION (`{ tokens, window, percent }`) AND NO HARNESS NAME.** IF you need a harness fact here, the design failed: put it in `harness-profile.WRAP_UP` or in the shell. `wrap-up-portability.test.js` drives this core with a fictional sensor and dialect and asserts its only import is `./sources/skill`.
More of this doc arrives when a gesture names its subject: `wrap-up-pure-part2.md`.
