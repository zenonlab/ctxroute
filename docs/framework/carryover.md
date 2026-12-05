---
match: [carryover-pure.js, carryover-pure.test.js, http-carryover.test.js]
mode: smart
threshold: 30
---
# carryover-pure.js — a frame that never connects no longer COSTS the content (1/4)
🔴 **THE LAST SILENT LOSS, PROVEN 2026-08-30 AND CLOSED 2026-08-31.** `emission-core.emit` persists
only what overflows the LAST frame of a plan, and it runs ONCE per invocation (frames 2..N replay the
memoized plan and write nothing). So when FEWER frames connect than the plan has chunks, the
leftovers were neither delivered nor queued — while `doc-seen-` already recorded the document
delivered, so no later action re-decided it. **MEASURED: 10 of 32 connections, chunks 11..19 of 19
never seen again, on any subsequent action.** Not a delay — a permanent, SILENT loss.
✅ **THE MECHANISM: when an invocation decides its plan it HARVESTS the unserved segments of the
other pending invocations of its scope and carries them itself.** Two causes, one remedy: "too much
More of this doc arrives when a gesture names its subject: `carryover-part2.md` to `carryover-part4.md`.
