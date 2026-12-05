---
mode: "smart"
threshold: 30
rules: [{"pattern":"split-scope-pure.js","scope":["collect-scope","emission-core.emit","emit"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"split-scope.test.js","scope":["collect-scope","emission-core.emit","emit"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}}]
---
# split-scope-pure.js — an action is SPLIT once, never once per frame (6/6)
every differential untouched (extension contract §6).
⚠️ **CEILING 16, LOWER THAN `collect-scope`'s 64 ON PURPOSE**: an entry holds the COMPOSED FRAMES of
an action — 193,495 characters measured — where a collection entry holds the bodies once. The live
set is a handful: the client opens at most one connection at a time.
⚠️ **TWO REAL SPLITS PER ACTION REMAIN, DECLARED**: `emission-core.emit` calls its own local
splitter on the deciding frame, so only the 31 REPLAYS go through the memo. Closing that last one
means routing `emit` through the injected split as well — measured at ~3 % of the gain, not taken.
