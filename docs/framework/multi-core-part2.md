---
mode: "smart"
threshold: 30
rules: [{"pattern":"worker-pool-pure.js","scope":["enotsup","listen","reuseport"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"worker-pool-pure.test.js","scope":["enotsup","listen","reuseport"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"thread-listener.test.js","scope":["enotsup","listen","reuseport"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"server-thread.js","scope":["enotsup","listen","reuseport"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"thread-pool-differential.test.js","scope":["enotsup","listen","reuseport"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}}]
---
# multi-core — ONE THREAD, ITS OWN SOCKETS. And sockets are not threads. (2/13)
which was already measured as `ENOTSUP`, and **one socket per thread is the industry shape adapted
to the constraint** — exactly what nginx does where reuseport is unavailable.
⚠️ **SAME FORM ON THE THREE KERNELS, ZERO PLATFORM BRANCH**: `listen()` on different ports needs no
special API. On Linux/macOS `reusePort` would give ONE url instead of N — a **wiring convenience**,
never a parallelism gain. Do not present it as an obligation (that mistake was made and corrected
within the hour). Those two kernels are where this repository has measured NOTHING about threads,
which is why the cell above runs on the CI matrix instead of living in a scratch directory.
🔴 **SOCKETS AND THREADS ARE TWO NUMBERS — the operator's second correction, and today's production
