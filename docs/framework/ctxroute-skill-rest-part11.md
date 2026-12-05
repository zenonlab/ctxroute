---
mode: "smart"
threshold: 30
rules: [{"pattern":"ctxroute","exclude":["explain.js","ctxroute/docs/","ctxroute-config.json","NOSKILL"],"scope":["settings.json"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"],"match":["-command","-commandPaths"]}}]
---
# ctxroute-skill-rest (11/29)
## Philosophy
Every MCP (Stripe, Odoo, SSH, infra...) is a risk boundary just like a critical file. Injectable file docs already cover files; `ctxroute` does the same for MCP servers — an invariant delivered AT the moment the agent touches the MCP, not a prose instruction you hope it remembers.
## Location
The code lives in its own folder, a separate git repo, pushable without mixing in the rest of the home directory. `settings.json` references it by absolute path.
