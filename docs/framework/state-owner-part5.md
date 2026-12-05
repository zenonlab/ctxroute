---
mode: "smart"
threshold: 30
rules: [{"pattern":"thread-channel-pure.js","scope":["drained"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"owner-ops.js","scope":["drained"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"owner-client.js","scope":["drained"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"state-owner-thread.js","scope":["drained"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"state-owner-entry.js","scope":["drained"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"thread-boot.js","scope":["drained"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"state-owner-thread.test.js","scope":["drained"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}}]
---
# state-owner — ONE memory, asked from another thread, synchronously (5/5)
verdict is POSTED to the main thread, which exits 90 as it always has — and every exit path first
asks the owner to SAVE and waits for its `DRAINED` flag, or the most frequent death of this daemon
would lose the arrival order of every invocation in flight while looking perfectly clean.
