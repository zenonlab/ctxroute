---
mode: "smart"
threshold: 30
rules: [{"pattern":"worker-pool-pure.js","scope":["thread-pool-differential.test.js"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"worker-pool-pure.test.js","scope":["thread-pool-differential.test.js"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"thread-listener.test.js","scope":["thread-pool-differential.test.js"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"server-thread.js","scope":["thread-pool-differential.test.js"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"thread-pool-differential.test.js","scope":["thread-pool-differential.test.js"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}}]
---
# multi-core — ONE THREAD, ITS OWN SOCKETS. And sockets are not threads. (7/13)
N server threads each bind their own sockets and do all the expensive work of their requests; ONE
owner thread holds the store and the three invocation tables and answers synchronously; the main
thread is a client like any other. Proven byte-identical by `test/thread-pool-differential.test.js`.
📐 **THE BENCH, on a QUIET machine, 4 sockets, 8 frames per action, resident corpus, 1 thread against
4**: 61 KB corpus → 0.50x / 0.94x / 1.08x at 1, 4 and 8 parallel actions · 365 KB → 0.57x / 0.81x /
0.96x · 1,464 KB → 0.87x / 0.95x / 0.85x. ⇒ **the pool COSTS between 0 and 45 %; it buys nothing
here.** 🛑 Do not sell a gain, and do not quote the 2.22x an earlier pass produced: that pass ran
WHILE the heavy lane was saturating the machine — observation sharing a window with intervention,
