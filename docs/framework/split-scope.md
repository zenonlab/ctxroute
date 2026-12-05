---
match: [split-scope-pure.js, split-scope.test.js]
mode: smart
threshold: 30
---
# split-scope-pure.js — an action is SPLIT once, never once per frame (1/6)
🔴 **MEASURED 2026-09-19, AND IT IS THE THIRD FLOOR OF THE SAME STAIRCASE.** `freshness-scope-pure`
stopped the daemon re-verifying its own code per frame; `collect-scope-pure` stopped it
re-collecting the corpus per frame. The SPLIT of that corpus was still recomputed by every one of
the 32 frames: **`budget.planFrames` called 32 times for ONE action**, `budget.js` accounting for
**26.7 % of the daemon's CPU** and its `fingerprint` alone for **16.3 %** (V8 CPU profile, real
corpus, 193,495 characters delivered per action).
✅ **MEASURED AFTER, A/B on the real server, twice each arm**: **180/186 ms → 128/131 ms per
action**, 32 real splits → **2**, and every delivered body IDENTICAL — one SHA-1 over the sorted
More of this doc arrives when a gesture names its subject: `split-scope-part2.md` to `split-scope-part6.md`.
