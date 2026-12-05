---
mode: "smart"
threshold: 30
rules: [{"pattern":"ctxroute","exclude":["explain.js","ctxroute/docs/","ctxroute-config.json","NOSKILL"],"scope":["*.json","lock.js","*.md",".md.example","doc-inject.js","file.js","mcp.js","legacy-mcp-inject.js","deny","protected-paths.json"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"],"match":["-command","-commandPaths"]}}]
---
# ctxroute-skill-rest (28/29)
- **Concurrency**: `state/*.json` is protected by a cross-process lock (`lock.js`) — Claude Code launches independent tool calls IN PARALLEL, so shared state without a lock is a real race, not a theoretical one.
## MCPs already documented
The maintainer's fleet documents its MCP servers in gitignored `docs/mcp/*.md` files (real invariants = personal data); the repo ships generic `.md.example` templates.
## ✅ Target architecture reached
Single hook `doc-inject.js` (matcher `*`) live in prod: `sources/file.js` + `sources/mcp.js` → `gate.js` (per-doc dedup, per-doc threshold). `legacy-mcp-inject.js` is NOT wired (kept only as the differential's oracle — the doctor requires its ABSENCE, otherwise double injection). Security `deny`/`ask` are removed by decision, reintroduction possible as a separate hook. Frontmatters are the ONLY source of rules; `protected-paths.json` is an INERT artifact, never write to it again. Doctrine (asset doctrine): no work item left open — scaling is dropping `.md` files, the engine no longer moves.
