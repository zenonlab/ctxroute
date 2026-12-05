---
mode: "smart"
threshold: 30
rules: [{"pattern":"worker-pool-pure.js","scope":["owningprocess","http.listeners","workers","assignsockets"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"worker-pool-pure.test.js","scope":["owningprocess","http.listeners","workers","assignsockets"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"thread-listener.test.js","scope":["owningprocess","http.listeners","workers","assignsockets"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"server-thread.js","scope":["owningprocess","http.listeners","workers","assignsockets"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"thread-pool-differential.test.js","scope":["owningprocess","http.listeners","workers","assignsockets"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}}]
---
# multi-core — ONE THREAD, ITS OWN SOCKETS. And sockets are not threads. (3/13)
is the proof**: four sockets, ONE thread (measured, a single `OwningProcess` on ports 8787-8790).
· a **SOCKET** buys ACCEPT QUEUE — 232 each on Windows, measured, strictly linear (1 → 232 ·
2 → 464 · 4 → 928), and it is the only lever that ever moved that ceiling.
· a **THREAD** buys PARALLELISM.
⇒ **SI you wire the pool, you MUST keep `http.listeners` and `workers` independent** and distribute
M sockets over N threads (`assignSockets`, socket `i` to thread `i % N`). Forcing them equal takes a
capacity away from both. The ONE constraint is `workers <= listeners`: a thread with no socket has
nothing to accept, and it is a NAMED REFUSAL, never a clamp — clamping starts a pool of a size
