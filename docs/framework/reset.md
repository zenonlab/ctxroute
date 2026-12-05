---
match: [ctxroute-reset.js, store-purge-gate.test.js]
mode: smart
threshold: 30
---
# ctxroute-reset.js — PreCompact: the ONLY real context flush (1/3)
✅ **THE INSTRUCTION BELOW IS NOW MECHANICAL (2026-08-07)**: `store-purge-gate.test.js` requires every declared store (`…PREFIX` in a file that uses `session-store`) to be in the purge loop — **derived from BOTH sides**, plus an inverse part (dead purge) and a negative-check. ⚠️ It raised a FALSE POSITIVE on the 1st run (`sources/skill.js`, an IDENTIFIER prefix and not a store one): hence the 2nd condition. 🛑 **WHAT IT DOES NOT PROVE**: that a reader TOLERATES the purge — that is semantic, therefore undecidable. Real regression of 08-07 (the canary lost its counter on PreCompact) ⇒ covered by a CASE test, not by this gate. Do not sell it beyond that.
⚠️ **THE PREFIX LIST IS EXHAUSTIVE OR IT IS WRONG.** The stores to purge: `doc-seen-` (dedup per doc) · `ctxroute-seen-` (legacy relic) · `turn-count-` (turn counter) · `plan-` (plan memoized per invocation) · `remainder-` (emission queue) · `category-` (the session's declared categories). **Forgetting one breaks nothing visible**: it produces docs never reinjected after compaction, or an orphan fragment — a SILENT defect, discovered sessions later. ✅ **SINCE 23/09/2026 THE LOOP ITERATES `memory-store-pure.stateStores()`**, the ONE declaration of a per-scope store that also gives it its lock class and its eviction class: a new store is ONE line there, and it is purged, locked and evicted with no second edit. 🛑 Never put a hand list back in this loop — three cells read it and turn red.
More of this doc arrives when a gesture names its subject: `reset-part2.md` to `reset-part3.md`.
