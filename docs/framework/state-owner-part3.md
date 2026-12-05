---
mode: "smart"
threshold: 30
rules: [{"pattern":"thread-channel-pure.js","scope":["undecidable","temporal-budget.json","owner-ops.js"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"owner-ops.js","scope":["undecidable","temporal-budget.json","owner-ops.js"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"owner-client.js","scope":["undecidable","temporal-budget.json","owner-ops.js"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"state-owner-thread.js","scope":["undecidable","temporal-budget.json","owner-ops.js"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"state-owner-entry.js","scope":["undecidable","temporal-budget.json","owner-ops.js"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"thread-boot.js","scope":["undecidable","temporal-budget.json","owner-ops.js"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"state-owner-thread.test.js","scope":["undecidable","temporal-budget.json","owner-ops.js"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}}]
---
# state-owner — ONE memory, asked from another thread, synchronously (3/5)
refusal (`undecidable`, `temporal-budget.json`). 🛑 The owner reads the DOORBELL **before** scanning:
reading it after is the classic lost wake-up.
🛑 **THE OWNER IS NEVER THE MAIN THREAD**, and the main thread is a CLIENT like every other
participant (slot 0, for the rendezvous lane). An owner on the main thread would make a blocked
server thread wait for a whole turn of the event loop instead of a futex wake — and getting work off
that loop is the entire purpose. One authority, no exception: the day one participant answers
locally, there are two memories again.
🔑 **ONE BODY, TWO CALLERS — that is what `owner-ops.js` is for.** With no pool the main thread CALLS
