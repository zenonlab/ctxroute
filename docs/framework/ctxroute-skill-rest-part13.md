---
mode: "smart"
threshold: 30
rules: [{"pattern":"ctxroute","exclude":["explain.js","ctxroute/docs/","ctxroute-config.json","NOSKILL"],"scope":["file-map.md","harness-contract.md","supported","degraded","incompatible","language.md","sources-must-not-know-the-harness","sources","gate.js","frontmatter.js","loader.js","lib-pure.js","collisions.js","command","path","pretool-core.js","guard-core.js","emit"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"],"match":["-command","-commandPaths"]}}]
---
# ctxroute-skill-rest (13/29)
## File map — ON-DEMAND: `FILE-MAP.md`
1 line per file, the EXHAUSTIVENESS net (a file off the list is a hole, never a judgement of importance). Read it as soon as you touch the repo's structure, update it in the same move. Never fold it back in here.
## Porting the framework to a NEW HARNESS — strict contract
The proof starts at the adopter's: published `HARNESS-CONTRACT.md` + `node tools/doctor.js --harness <payload.json>` on a REAL payload ⇒ `supported`/`degraded`/`incompatible`. The public language reference is `LANGUAGE.md` (derived AUTO blocks, never copied). The engine is portable BY CONSTRUCTION (`sources-must-not-know-the-harness`, checks IMPORTS AND literals).
1. **ABSOLUTELY FORBIDDEN**: modifying `src/sources/`, `gate.js`, `frontmatter.js`, `loader.js`, `lib-pure.js`, `collisions.js` for a port — wrong layer, stop.
1bis. **Detect by SHAPE, never by name-list.** A shell is recognized by the PRESENCE of a `command` param, never a tool-name enumeration (born stale, fails silently). Path keys are never guessed by name (`path`/`file`/`dir` is an anglophone convention, silently blind to other languages) — what `match` cannot reach is targeted with `tool`+`scope`, never a guess.
2. **What to write, per event — NEVER a copy**: gate bodies live in shared cores (`pretool-core.js` = PreToolUse, `guard-core.js` = PostToolUse); a shell = stdin + the dialect's `emit` (~15-50 lines). Check whether the existing gate wires AS-IS first. Missing capability = EXPLICIT degradation commented in the emit, never silent.
