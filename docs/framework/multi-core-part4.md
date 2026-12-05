---
mode: "smart"
threshold: 30
rules: [{"pattern":"worker-pool-pure.js","scope":["pretool-core.run","lock.js","pretool-core","collect","withlock"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"worker-pool-pure.test.js","scope":["pretool-core.run","lock.js","pretool-core","collect","withlock"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"thread-listener.test.js","scope":["pretool-core.run","lock.js","pretool-core","collect","withlock"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"server-thread.js","scope":["pretool-core.run","lock.js","pretool-core","collect","withlock"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"thread-pool-differential.test.js","scope":["pretool-core.run","lock.js","pretool-core","collect","withlock"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}}]
---
# multi-core — ONE THREAD, ITS OWN SOCKETS. And sockets are not threads. (4/13)
nobody declared.
🛑 **EXACTLY ONE PIECE OF WORK MAY LEAVE THE LOOP, AND THE REASON IS THE LOCK.** `pretool-core.run`
takes the cross-process lock and `lock.js` BUSY-WAITS, so an async critical section lets one request
hold the lock while another spins for the full deadline — a self-deadlock that reads as a slow
daemon. **The COLLECTION is outside that lock** (`pretool-core` calls `collect` before `withLock`)
and it is the expensive half. 🛑 SI you want to move anything else onto a thread, you MUST first
prove it is reached OUTSIDE `withLock`.
🔴 **HOW THE THREE INVOCATION TABLES ARE SHARED IS AN OPEN DESIGN FORK — NOT A WIRING DETAIL.**
