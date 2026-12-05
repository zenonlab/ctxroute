---
mode: "smart"
threshold: 30
rules: [{"pattern":"thread-channel-pure.js","scope":["op_names","process.exit"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"owner-ops.js","scope":["op_names","process.exit"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"owner-client.js","scope":["op_names","process.exit"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"state-owner-thread.js","scope":["op_names","process.exit"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"state-owner-entry.js","scope":["op_names","process.exit"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"thread-boot.js","scope":["op_names","process.exit"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"state-owner-thread.test.js","scope":["op_names","process.exit"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}}]
---
# state-owner — ONE memory, asked from another thread, synchronously (4/5)
those functions; with a pool the owner APPLIES the very same ones. ⇒ **SI you add a table or store
operation, you MUST add it to `OP_NAMES`** (closed vocabulary, fail-closed dispatch) **and say
whether it INVALIDATES** — the client's read memo is dropped whenever the shared generation moves,
which is what makes a memo fail towards a round trip instead of towards a second memory.
🛑 **A PAYLOAD ABOVE THE SLOT IS A NAMED REFUSAL, NEVER A TRUNCATION** (4 MB against a measured
313 KB plan). Half a plan reads exactly like a whole one. The only clamped thing is a REFUSAL
MESSAGE, because a slot too small to carry a plan can be too small to carry the sentence about it.
⚠️ **A THREAD CANNOT KILL THE PROCESS**: `process.exit()` in a worker ends the WORKER. A stale-code
