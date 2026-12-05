---
match: [freshness-scope-pure.js, freshness-scope.test.js]
mode: smart
threshold: 30
---
# freshness-scope-pure.js — the code is verified ONCE PER ACTION, never per frame (1/3)
🔴 **PROFILED 2026-08-31, AND IT WAS 30 % OF THE DAEMON'S WORKING TIME.** The point-of-use freshness
check (`stale-code.observe()`, the guarantee that a daemon never serves code it did not compile) ran
on EVERY frame. One action is 32 frames and each verification reads 36 modules ⇒ **1,152 file reads
to answer a question whose answer cannot change between them**. `node --cpu-prof` on the live daemon
under a REAL Claude Code burst: 2,232 ms of `readFileSync` out of 7.5 s of work, **95 % of it from
this one check**. The daemon is SINGLE-THREADED: every millisecond there is a millisecond it accepts
nobody, and the kernel then refuses connections on a server that is perfectly alive.
✅ **MEASURED AFTER**: disk reads **2,342 → 215 ms** (÷11) · daemon work 7,440 → 4,919 ms · lost
More of this doc arrives when a gesture names its subject: `freshness-scope-part2.md` to `freshness-scope-part3.md`.
