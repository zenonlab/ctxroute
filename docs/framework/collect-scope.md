---
match: [collect-scope-pure.js, collect-scope.test.js]
mode: smart
threshold: 30
---
# collect-scope-pure.js — the corpus is COLLECTED once per ACTION, never per frame (1/4)
🔴 **MEASURED 2026-09-18, AND IT IS `freshness-scope-pure.js`'s DEFECT ONE LAYER UP.** The harness
opens ONE connection PER FRAME and an action is 32 frames, so `collect-core.collectAll` — **6.36 ms
on the real corpus with the resident cache armed** — ran 32 times to answer a question whose answer
cannot change between them. One real 32-frame action: **282.92 ms of single-threaded CPU, of which
~198 ms was that recomputation.**
✅ **MEASURED AFTER, byte-for-byte differential on that same action**: **510.7 → 143 ms**, 25
emissions and 190,276 characters IDENTICAL, **ONE** real collection instead of 32.
🔑 **WHY IT IS NOT A LATENCY QUESTION**: the daemon is SINGLE-THREADED, so every millisecond here is
More of this doc arrives when a gesture names its subject: `collect-scope-part2.md` to `collect-scope-part4.md`.
