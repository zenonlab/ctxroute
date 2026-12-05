---
mode: "smart"
threshold: 30
rules: [{"pattern":"thread-channel-pure.js","scope":["carryover.pendingfor","withlock","lock.js","atomics.wait"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"owner-ops.js","scope":["carryover.pendingfor","withlock","lock.js","atomics.wait"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"owner-client.js","scope":["carryover.pendingfor","withlock","lock.js","atomics.wait"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"state-owner-thread.js","scope":["carryover.pendingfor","withlock","lock.js","atomics.wait"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"state-owner-entry.js","scope":["carryover.pendingfor","withlock","lock.js","atomics.wait"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"thread-boot.js","scope":["carryover.pendingfor","withlock","lock.js","atomics.wait"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"state-owner-thread.test.js","scope":["carryover.pendingfor","withlock","lock.js","atomics.wait"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}}]
---
# state-owner — ONE memory, asked from another thread, synchronously (2/5)
`carryover.pendingFor` INSIDE `withLock`, and `lock.js` BUSY-WAITS: an asynchronous round trip there
lets one thread hold the lock while another spins for the whole deadline — a self-deadlock that
reads as a slow daemon. 📐 Measured: one blocking round trip costs **1.48-1.65 µs** against
**~1,300 µs** for ONE acquisition of the cross-process lock this daemon already pays, so routing a
whole action (32 frames × 3 operations) costs **0.15 ms against ~133 — 0.11 %**.
🔴 **A BARE `Atomics.wait` BLOCKS FOR EVER ON ONE MISSED WAKE-UP** — it hung a probe for ten minutes
on 0.4 s of CPU. ⇒ **SI you write any wait here, it must be BOUNDED *and* RE-CHECK in a loop**: the
bound turns *"I was not woken"* into *"look again"*, it buys no speed, and its exhaustion is a NAMED
