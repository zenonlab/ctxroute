---
mode: "smart"
threshold: 30
rules: [{"pattern":"ctxroute","exclude":["explain.js","ctxroute/docs/","ctxroute-config.json","NOSKILL"],"scope":["{server}.md"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"],"match":["-command","-commandPaths"]}}]
---
# ctxroute-skill-rest (19/29)
## Adding an MCP to the standard
1. Create `docs/mcp/{server}.md`. The framework imposes NEITHER size NOR format — a doc of any size MUST be delivered; if it doesn't get through, the defect is in the transport, never in the doc. "<10 lines, 1 line = 1 invariant, imperative tone" is this fleet's USAGE convention (anti-dilution), never present it as an engine rule.
2. That's all — no code to write, the generic hook reads every `.md` of the folder on the fly.
3. Document as soon as an MCP has an invariant/pitfall/context to convey (almost always), not only after an incident.
