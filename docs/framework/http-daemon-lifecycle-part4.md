---
mode: "smart"
threshold: 35
rules: [{"pattern":"http-daemon-lifecycle.test.js","scope":["emfile","cluster","sched_none","econnrefused","sched_rr","econnreset","http-lane-reference.md"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}}]
---
# http-daemon-lifecycle.test.js — the daemon lives for weeks, or it does not ship (4/4)
🔴 **THE "PORT-HOLDING PARENT" IS REFUSED ON WINDOWS — MEASURED, after THREE agents stalled on it.** ① passing an ACCEPTED SOCKET throws `EMFILE` on the first call ② `cluster` does not cover it (`SCHED_NONE` puts the listening socket in the worker ⇒ `ECONNREFUSED` on its death; `SCHED_RR` dispatches instead of queuing ⇒ `ECONNRESET`) ③ passing the LISTENING SERVER works and the parent does keep the port, but a connection issued while no child accepts is **NEVER RESOLVED** — not refused, not reset, it hangs. 🛑 So the parent makes the window WORSE: a fast noisy failure beats a silent hang. Cell ⑥ is win32-only with anti-vacuity, and it is a **DRIFT-TEST on a third party**: if it ever turns RED, Windows gained the capability. Do NOT re-research this.
🛑 **RECYCLING ON AN EXACT COUNT IS DROPPED, NOT POSTPONED.** It existed only to BOUND a leak; cell ⑤ finds zero accumulation, and on Windows each recycle reopens the hang above. **A cure with no measured disease is not shipped.** Reopen only if a count moves.
📚 History and eliminated hypotheses: `http-lane-reference.md` (`inject: never`).
