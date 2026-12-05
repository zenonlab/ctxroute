---
rules: [{"pattern":"state-crdt-pure.js","scope":[["ctxroute"],["decided"]],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"state-crdt-pure.test.js","scope":[["ctxroute"],["decided"]],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"state-crdt-pure.property.test.js","scope":[["ctxroute"],["decided"]],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}}]
mode: "smart"
threshold: 47
---
# state-crdt-pure — WRITES THAT COMMUTE, so no lock has to be right (2026-08-23) (3/5)
🔴 **COMPACTION IS SAFE ONLY UNDER CAUSAL STABILITY, and the counter-example is a CELL (⑥c), not a hope.** Removing an id present in BOTH sets leaves the difference unchanged LOCALLY — but a peer holding only the `decided` half re-owes it at the next merge. ⇒ **the MERGE is lock-free, the COLLECTION is not**: compact at a point of quiescence (under the belt lock, or at PreCompact where the record dies anyway), never on the hot path. ⚠️ Compaction returns the NAMES it removed and its cells assert them (47 of 50 measured): a cleaner that matches nothing is indistinguishable from one that works.
