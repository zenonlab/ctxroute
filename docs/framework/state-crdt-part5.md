---
rules: [{"pattern":"state-crdt-pure.js","scope":[["ctxroute"],["gate.decide","turn-core.bump","emission-core.emit","*.property.test.js"]],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"state-crdt-pure.test.js","scope":[["ctxroute"],["gate.decide","turn-core.bump","emission-core.emit","*.property.test.js"]],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"state-crdt-pure.property.test.js","scope":[["ctxroute"],["gate.decide","turn-core.bump","emission-core.emit","*.property.test.js"]],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}}]
mode: "smart"
threshold: 47
---
# state-crdt-pure — WRITES THAT COMMUTE, so no lock has to be right (2026-08-23) (5/5)
⚠️ **THE DIFFERENTIAL COMPARES THE DECISION, NEVER THE STORED BYTES** — the two representations are deliberately different, so comparing bytes would compare the thing being changed. Oracle = the REAL engine (`gate.decide`, `turn-core.bump`, `emission-core.emit`), never a re-description of it.
⚠️ **THE LAWS ARE GENERATED (`*.property.test.js`) AND TWINNED DETERMINISTICALLY** — fast-check never enters the mutation runner, so a law proven only there leaves its mutant alive.
