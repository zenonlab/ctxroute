---
mode: "smart"
threshold: 30
rules: [{"pattern":"protocol-routes-pure.js","scope":["object.freeze","wiring-generate.js","plan","paths.httpendpoint","wiring.json","transport","?frame=k&frames=n"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"protocol-routes-pure.test.js","scope":["object.freeze","wiring-generate.js","plan","paths.httpendpoint","wiring.json","transport","?frame=k&frames=n"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}}]
---
# protocol-routes-pure.js — the route names of our protocol, ONE owner (2/2)
⚠️ **A FUNCTION, NOT A MODULE-LEVEL OBJECT**: a literal evaluated at load is a STATIC mutant the perTest runner can never kill. A fresh table per call is also why it needs no `Object.freeze`.
⚠️ **THE WIRING READS IT TOO**: `tools/wiring-generate.js` passes the gate route to `plan()` as a MACHINE FACT, exactly as it passes `paths.httpEndpoint()`. An endpoint or a route re-declared in `wiring.json`'s `transport` is a NAMED REFUSAL.
⚠️ **THE QUERY IS OURS**: `?frame=k&frames=N` is appended to the gate route. A route carrying its own query would put two `?` in one URL — coordinates nobody can read back.
