---
rules: [{"pattern":"scale-bench.test.js","scope":[["ctxroute"],["turn')","withlock","turncore.bump"]],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}}]
mode: "smart"
threshold: 186
---
# scale-bench.test.js: the SLOPE at the real sizing, never a millisecond (4/20)
🔴 **AND WIDENING WAS NOT ENOUGH EITHER — THE LOCK IS 99.9 % OF A REQUEST, MEASURED 2026-08-25.** On a quiet machine cell ① was GREEN and cell ② FAILED at **1.15x**: "certifying, not measuring". Three quantities isolated on the same store and the same address settle it: one whole `handle('/turn')` **1,267,266 ns** · `withLock` on an EMPTY critical section **1,413,648 ns** · `turnCore.bump` alone **1,254 ns**. The work whose cost CAN depend on the held state is **0.1 %** of what was timed, so a defect had to multiply it by ~1,000 before the ratio moved. Widening again is arithmetically closed: C ≈ 1.35 ms against a ≈ 156 ns/scope ⇒ the constant is worth **~8,600 scopes**, and clearing 1.67 would need a top level of ~5,500 — above the 4096 ceiling, where the LRU runs and the axis stops measuring held state.
