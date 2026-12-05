---
rules: [{"pattern":"http-server.js","scope":[["ctxroute"],["deadline.arm","timeout","doc-inject.output","error","eaddrnotavail","onaddressinuse","onlanelost","eaddrinuse","bind-failed"]],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}}]
mode: "smart"
threshold: 44
---
# http-server.js — the SAME gate, served over a socket (LIVE since 2026-08-22) (4/8)
🛑 **NO `deadline.arm()` here** — a deliberate inversion of the rule every other shell follows: the deadline kills zombie hook PROCESSES, a daemon is meant to outlive its request. The bound belongs to the harness `timeout`.
⚠️ **THE DIALECT IS NOT REIMPLEMENTED**: the response JSON comes from `doc-inject.output()`, the function the spawn lane uses. A second copy is a twin that drifts.
🛑 **A BIND ERROR IS NEVER SWALLOWED.** A registered `error` listener SUPPRESSES the throw, so every code the builder did not know left the daemon **ALIVE AND DEAF** (`listening === false`, no exception, no log) — measured on Node 22.15.1 with `EADDRNOTAVAIL`. ⇒ a code leaves quietly ONLY if a caller CLAIMED it by name (`onAddressInUse`, `onLaneLost`); anything unclaimed RETHROWS. **Enumerating what to die on is how a guard is born stale.**
🛑 **AND THE TWO LANES DECIDE THE OPPOSITE, DELIBERATELY — never "harmonise" them.** The rendezvous degrades ONE lane and keeps serving. The reverse is not symmetric: a port-less daemon still takes the rendezvous, so it **squats the address its own replacement needs** and every supervised restart dies on `EADDRINUSE`. The PORT lane therefore records `bind-failed` and DIES, handing recovery to the supervisor and the boot task. It never retries — that would be the reconciler's job, done from the one place that cannot see whether the address is coming back.
