---
mode: "smart"
threshold: 42
rules: [{"pattern":"State.tla","scope":["transport.tla","atmostoncedelivery"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"state-runs.json","scope":["transport.tla","atmostoncedelivery"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"state-spec-gate.test.js","scope":["transport.tla","atmostoncedelivery"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"store-resolve.js","scope":["transport.tla","atmostoncedelivery"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"memory-store-pure.js","scope":["transport.tla","atmostoncedelivery"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}}]
---
# specs/tla/State.tla — TLA+ spec of the DURABILITY frontier (2026-08-23) (4/4)
⚠️ **NOT MODELLED, STATED NOT HIDDEN**: which record a writer decides to produce (that is `Transport.tla`'s `AtMostOnceDelivery`), the fail-open lock timeout (it writes nothing, so it can neither lose nor create a record), and LIVENESS.
