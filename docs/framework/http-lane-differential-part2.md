---
mode: "smart"
threshold: 30
rules: [{"pattern":"http-lane-differential.test.js","scope":["http-lane-reference.md"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}}]
---
# http-lane-differential.test.js — the two lanes answer the SAME bytes, or one of … (2/2)
⚠️ **ONE THING THIS SUITE CANNOT SEE, stated so nobody inherits a false closure**: it compares ANSWERS, so it is blind to a connection that never arrived. Delivery loss is a transport question and lives in `http-lane-reference.md`; a green here says the lane is CORRECT, never that it is COMPLETE.
📚 History and eliminated hypotheses: `http-lane-reference.md` (`inject: never`).
