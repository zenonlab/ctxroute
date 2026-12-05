---
mode: "smart"
threshold: 30
rules: [{"pattern":"ctxroute","exclude":["explain.js","ctxroute/docs/","ctxroute-config.json","NOSKILL"],"scope":["ctxroute-config.json","readme.md","enabled","shownotification","servers.{name}","subtoolparam","filtermode","filterlist","defaults.{source}","\"none\"","gate.js"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"],"match":["-command","-commandPaths"]}}]
---
# ctxroute-skill-rest (21/29)
## Configuring `ctxroute-config.json`
The full example, the OS-conventional address and its precedence order are in `README.md` — never duplicated here. Engineering invariants NOT in the README:
- **`enabled`** cuts injection AND state tracking; distinct from `showNotification`, which only hides the visible badge.
- **PER-DOC cadence lives in the doc's own frontmatter**, never the JSON (precedence: frontmatter > global). `servers.{name}` is STRUCTURAL only (`subToolParam`) — the schema REJECTS mode/threshold there.
- **`filterMode`**/**`filterList`** (an entry = an MCP server, an exact tool name, or `*`): `defaults.{source}` cascades ABOVE the global (a `"none"` there UNSUBSCRIBES the category). Single application point = `gate.js` — a source poses, it never filters. Observable: `🚫 N doc(s) excluded by filterMode/filterList` badge, once per action.
