---
mode: "smart"
threshold: 30
rules: [{"pattern":"ctxroute","exclude":["explain.js","ctxroute/docs/","ctxroute-config.json","NOSKILL"],"scope":["harness-profile.js","harness-profile-gate.test.js","language-spec.js","spec-differential.test.js"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"],"match":["-command","-commandPaths"]}}]
---
# ctxroute-skill-rest (12/29)
## The 3 bricks (know them before touching the engine)
- **`harness-profile.js`** — the harness dialect as DATA (path keys, patch tools). Porting = editing this file. Derived gate: `harness-profile-gate.test.js`.
- **`language-spec.js`** — the INDEPENDENT MODEL of the semantics, written from INTENT. The only judge of what the language MUST do; every other test calls the engine, hence proves what it DOES.
- **`spec-differential.test.js`** — confronts the model with the engine EXHAUSTIVELY. That is where a false semantics turns red.
