---
mode: "smart"
threshold: 30
rules: [{"pattern":"worker-pool-pure.js","scope":["http-lane.md","econnrefused","listen"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"worker-pool-pure.test.js","scope":["http-lane.md","econnrefused","listen"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"thread-listener.test.js","scope":["http-lane.md","econnrefused","listen"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"server-thread.js","scope":["http-lane.md","econnrefused","listen"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"thread-pool-differential.test.js","scope":["http-lane.md","econnrefused","listen"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}}]
---
# multi-core — ONE THREAD, ITS OWN SOCKETS. And sockets are not threads. (12/13)
re-measure before reopening it, because the baseline it was sized against has moved twice in one day (this, and the 35 MB snapshot that was blocking the loop 183 ms).
⚠️ **AND `http-lane.md`'S SENTENCE STAYS TRUE WHERE IT WAS WRITTEN**: *"more CORES change nothing —
waiting is not computing"* is about the `ECONNREFUSED` class, where 100 % of the elapsed time is the
CLIENT's body. It is NOT a verdict on a daemon that is CPU-saturated, which this one measurably is.
Two different questions; do not quote one for the other.
🛑 **SOCKET ACTIVATION + A POOL IS A NAMED REFUSAL TO START**: serving an INHERITED descriptor from a
worker thread is UNMEASURED on every kernel here. Exit condition, written so it can be closed: measure
`listen({fd})` from a worker on the three kernels, then delete the refusal in that same gesture.
