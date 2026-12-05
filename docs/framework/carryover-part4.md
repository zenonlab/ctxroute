---
mode: "smart"
threshold: 30
rules: [{"pattern":"carryover-pure.js","scope":["observe","takeover","markharvested","isharvested","pendingfor"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"carryover-pure.test.js","scope":["observe","takeover","markharvested","isharvested","pendingfor"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"http-carryover.test.js","scope":["observe","takeover","markharvested","isharvested","pendingfor"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}}]
---
# carryover-pure.js — a frame that never connects no longer COSTS the content (4/4)
took the leftovers over — needs the entry `observe` made) and `takeOver` (the mod lane served the
call WHOLE in one request — CREATES the entry, since `observe` refuses a single frame). 🛑 IF you call
`markHarvested` for a single-frame invocation it does NOTHING, silently: use `takeOver`. Both are read
by `isHarvested`, and a taken-over entry owes nothing (`served === nbFrames`), so `pendingFor` never
lists it.
