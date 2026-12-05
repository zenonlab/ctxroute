---
mode: "smart"
threshold: 30
rules: [{"pattern":"worker-pool-pure.js","scope":["cluster"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"worker-pool-pure.test.js","scope":["cluster"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"thread-listener.test.js","scope":["cluster"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"server-thread.js","scope":["cluster"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"thread-pool-differential.test.js","scope":["cluster"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}}]
---
# multi-core — ONE THREAD, ITS OWN SOCKETS. And sockets are not threads. (6/13)
backlog under "MESURÉ LE 19/09" — none is chosen, and the one that looks most likely needs a
measurement first (what a synchronous thread round-trip really costs against the ~1.3 ms a
cross-process lock acquisition already costs).
⚠️ **AND IT DOES NOT REHABILITATE `cluster`, it buries it deeper**: N processes cannot even reach a
shared buffer. That is why it stays refused — N memories are N copies of the tables, i.e. the defect
measured the same morning (one table per socket ⇒ chunks 1-8 delivered FOUR times, chunks 9-17
never). The duplication was visible; the loss was not.
✅ **IT IS WIRED SINCE 2026-09-20 — AND THE MEASURED GAIN IS ZERO. SAY IT THAT WAY.**
