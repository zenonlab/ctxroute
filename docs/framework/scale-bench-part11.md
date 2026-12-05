---
rules: [{"pattern":"scale-bench.test.js","scope":[["ctxroute"],["connection","handle"]],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}}]
mode: "smart"
threshold: 186
---
# scale-bench.test.js: the SLOPE at the real sizing, never a millisecond (11/20)
🛑 **THE REFUSAL NAMES A SATURATED MACHINE, not background activity.** `nu ≥ BAR` ⇒ loud "THIS RUN CANNOT DECIDE", never a quiet green, and never a widened bar. MEASURED 2026-08-25: `nu` = 1.09 and 1.35 against a 2.83 bar.
🔴 **CONNECTIONS OPEN IN WAVES OF 64 — a KERNEL fact, measured:** one burst overruns the LISTEN BACKLOG and Windows REFUSES what it cannot queue (64 → 0 refused · 128 → 0 · 256 → 152 · 512 → all 512). Not a bigger backlog (one kernel's number, we ship on three) and not a timer: each wave is drained by the server's own `connection` event. A bench that dies there measures the accept queue and gets read as if it had measured our cost.
🛑 **THE REAL PATH IS EXERCISED ON EVERY TIMED CALL — `handle()`, the real lock, the real store — AND THE CONSTANTS ARE PRICED OUTSIDE THE CLOCK**: the socket (0.17 ms, measured on the HTTP track) and, since 2026-08-25, the cross-process lock (~1.3 ms, measured by axis D). Both are flat in the quantity each axis moves, and a constant cannot change a slope — it can only bury one. The WALL figure per request is PRINTED beside every reading, asserted on by NOTHING, so the price of the lock stays visible on a GREEN run. Axis B's in-flight round trips are the REALITY anchor: PRINTED too, and judged by nothing — one point has nothing to compare with.
