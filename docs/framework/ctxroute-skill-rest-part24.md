---
mode: "smart"
threshold: 30
rules: [{"pattern":"ctxroute","exclude":["explain.js","ctxroute/docs/","ctxroute-config.json","NOSKILL"],"scope":["{server}.md","{tool}.md","{subtool}.md","servers.{server}.subtoolparam"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"],"match":["-command","-commandPaths"]}}]
---
# ctxroute-skill-rest (24/29)
## 3-level granularity for MCP docs (CONCATENATED, global → specific)
1. `docs/mcp/{server}.md` — whole server.
2. `docs/mcp/{server}/{tool}.md` — precise tool.
3. `docs/mcp/{server}/{subTool}.md` — for a single-tool proxy MCP whose real operation is a parameter, enabled via `servers.{server}.subToolParam`.
