---
rules: [{"pattern":"scale-bench.test.js","scope":[["ctxroute"],["turn","emit","max_durable","doc-seen-","pretool","sous_lots"]],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}}]
mode: "smart"
threshold: 186
---
# scale-bench.test.js: the SLOPE at the real sizing, never a millisecond (3/20)
🔴 **A'S RANGE WAS WIDENED TO 384…3072 ON 2026-08-23 BECAUSE THE LOCK BURIED THE SIGNAL, and that is "shrink the constant", never "move the bar".** `/turn` and `/emit` now take the real cross-process lock: **421 µs per request MEASURED** (mkdir+rmdir 326 µs, parent `mkdir -p` 123 µs) where the work used to be ~3 µs, so at 128…1024 the sabotage read **1.18x against 1.67** and cell ② reddened *"certifying, not measuring"* — correctly. Fit `C + a·N`: a ≈ 165 ns/scope, i.e. the constant is worth ~2,550 scopes. Widened: **1.87 / 1.99 measured, healthy 1.06 / 1.13.** 🛑 The top is DERIVED as ¾ of `MAX_DURABLE`; the last quarter is for the `doc-seen-` scopes the `/pretool` track creates, and a cell REFUSES a run where the LRU ran (that would be eviction, not held state). ⚠️ `SOUS_LOTS` 5→9 in the same gesture: at five the same sabotage read 1.97/1.87/**1.71** — a verdict landing within 2 % of the line is a cell that will flip, then be disarmed.
