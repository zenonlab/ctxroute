---
mode: "smart"
threshold: 30
rules: [{"pattern":"ctxroute","exclude":["explain.js","ctxroute/docs/","ctxroute-config.json","NOSKILL"],"scope":[".githooks","pre-commit","commit-msg","@returns","docfacts"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"],"match":["-command","-commandPaths"]}}]
---
# ctxroute-skill-rest (27/29)
## Quality — gates (`npm run check:all` before any substantial commit)
- **Tests, THREE LEVELS, never climb higher than needed**: `npm run t -- <file>` (module-graph-derived, the default while working) · `npm test` (fast lane, every edit) · `npm run test:all` (everything, locally, once per work session). Lane classification is DERIVED from content (spawn/env-mutation ⇒ heavy lane) — a new suite lands in the right box by itself.
- **Stryker mutation**: `npm run test:mutation`, mutates every pure module (I/O never mutated — isolate the decision before mutating). Break 99%, per-file floor 100% (an average threshold is blind to one collapsing file). A survivor is KILLED (targeted test) or ELIMINATED (dead code removed), NEVER waved through by lowering a threshold.
- **`.githooks/`** holds the repo's two BLOCKING gates (`pre-commit` anti-leak, `commit-msg`) — the one deliberate exception to "gates never block", because the damage avoided (a public leak) is irreversible. Never add other suites to it.
- **Types**: `npm run check:types` = `tsc -p jsconfig.json`, JSDoc+checkJs, 0-error ratchet — catches nonexistent properties and LYING JSDoc (a block must be GLUED to its function; prose `@returns` is parsed as a tag).
- **Coupling**: `npm run check:coupling` = dependency-cruiser (purity rules) + jscpd (0% duplication tolerance beyond 1%).
- **`docfacts`**: `<!-- AUTO:name -->` blocks GENERATED from the constants (`node tools/language-doc.js --write`), gated on drift. Writing an ENUMERABLE fact in prose is FORBIDDEN — it is a copy, and a copy drifts; prose keeps only the judgement.
