---
mode: "smart"
threshold: 30
rules: [{"pattern":"ctxroute","exclude":["explain.js","ctxroute/docs/","ctxroute-config.json","NOSKILL"],"scope":["budget-frames-reference.md","http-lane-reference.md","transport-reliability-reference.md","canary.js","canary-check.js","alive","dead","undecidable","[source:","canary.json"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"],"match":["-command","-commandPaths"]}}]
---
# ctxroute-skill-rest (18/29)
Full protocol rationale, bandwidth history, and every closed transport defect: `budget-frames-reference.md`, `http-lane-reference.md`, `transport-reliability-reference.md`.
## CANARY — the only witness watching the OTHER END of the pipe
Everything else here tests itself (the doctor spawns OUR hook with OUR payload). The canary (`canary.js` PURE + `canary-check.js` shell, UserPromptSubmit) decides `alive`/`dead`/`undecidable` on: *we emitted N times, did it ARRIVE?* — DECIDABLE via a `[source: …]` trace in the transcript; we never compare received vs expected. The denominator is OUR OWN emission counter; the search is for OUR OWN `[source:` substring — zero harness dialect, one shell for every product. Silent when healthy (a permanent alarm becomes wallpaper); threshold = 25 emissions as a sample size, reading bounded to 2MB from the transcript's end. The alarm never rides the tested pipe (an injection would die with what it reports) — output is `state/canary.json`, read by a displayer OUTSIDE the framework. The framework neither ships nor depends on any displayer.
Full incident history (the self-contradiction found by grep, the ㉘ false-green defect): `transport-reliability-reference.md`.
