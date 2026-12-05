---
mode: "smart"
threshold: 30
rules: [{"pattern":"worker-pool-pure.js","scope":["sharedarraybuffer","atomics.add","carryover.pendingfor","withlock"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"worker-pool-pure.test.js","scope":["sharedarraybuffer","atomics.add","carryover.pendingfor","withlock"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"thread-listener.test.js","scope":["sharedarraybuffer","atomics.add","carryover.pendingfor","withlock"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"server-thread.js","scope":["sharedarraybuffer","atomics.add","carryover.pendingfor","withlock"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"thread-pool-differential.test.js","scope":["sharedarraybuffer","atomics.add","carryover.pendingfor","withlock"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}}]
---
# multi-core — ONE THREAD, ITS OWN SOCKETS. And sockets are not threads. (5/13)
The wiring sends frame `k` to port `k mod N`, so ONE action's 32 frames land on ALL the threads and
the tables MUST be reachable from all of them. 🔴 **MEASURED 2026-09-19, AND IT REFUTES WHAT THIS
DOC FIRST SAID**: a `Map` handed to a thread is **COPIED, never shared** — the worker writes an
entry and the main thread never sees it, each thread having its own V8 isolate. Only a
`SharedArrayBuffer` crosses (`Atomics.add` in the worker, the new value read from the main thread).
🛑 **SI you wire the tables, you MUST NOT simply pass them**, and the option you pick must keep the
handler SYNCHRONOUS: `carryover.pendingFor` is called INSIDE `withLock`, so an async round-trip
there is the self-deadlock forbidden above. The candidates and what separates them are in the
