---
rules: [{"pattern":"scale-bench.test.js","scope":[["ctxroute"],["connection","tenues","doc-seen-","test.sequential","integration","sequence.concurrent","connect","listening","finally","terminate"]],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}}]
mode: "smart"
threshold: 186
---
# scale-bench.test.js: the SLOPE at the real sizing, never a millisecond (12/20)
🛑 **ANTI-VACUITY IS LOAD-BEARING, and axis B has two ways to measure nothing:** never open the sockets, or open them client-side while the server never accepts. Hence the SERVER's own `connection` count per level, plus `tenues` and `portees === 128` both read BEFORE the round trips (the anchor opens its own sockets and creates a `doc-seen-` scope: reading after reported 544 vs 512 and accused sockets of dying when none had).
🛑 **EVERY CELL PRINTS ITS READINGS, RATIOS, JITTER AND BATCH SIZES BEFORE ASSERTING**, success included. A gate that only speaks when it fails turns its own threshold into folklore.
⚠️ **`test.sequential` ON ALL SIX — LOAD-BEARING.** The `integration` lane is `sequence.concurrent`, so by default the four drivers would time themselves while competing: that corrupts the RATIO, not just the noise. **Load imposed: ONE node process at a time, ~2048 loopback fds, tens of MB** — axis B's clients are SOCKETS, never processes.
⚠️ **NO TIMER, EVER**: readiness = the socket's own `connect`/`listening` event and the server's `connection` handler resolving a promise; axis D's barrier = a worker MESSAGE (every thread says it is ready, blocks on `once('message')`, the main thread — the only party that KNOWS — says go); completion = the child's EXIT; the driver is killed in a `finally` on every path and every worker is `terminate()`d at every level. **HEAVY LANE by content**: no per-test timeout, the global 30 s applies, and it runs on every push.
