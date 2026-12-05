---
mode: "smart"
threshold: 30
rules: [{"pattern":"ctxroute","exclude":["explain.js","ctxroute/docs/","ctxroute-config.json","NOSKILL"],"scope":["config.skills","servers","rules:","session","{server}.md"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"],"match":["-command","-commandPaths"]}}]
---
# ctxroute-skill-rest (26/29)
- **Skill by perimeter = the 4th trigger** (`config.skills`): auto-injects the WHOLE body, read live from the harness's skills folder (never copied), on file (`match`/`scope`/`exclude`/`rules`) OR MCP (`servers`, 3 grains) OR tool (`tool`, exact name + wildcard) — 3 dimensions, reused in union, full docs↔skills parity. Pointer fallback only if the file is unreadable.
- **A file's location = its trigger**: frontmatter `rules:` (file) · path `docs/mcp/` (server) · folder `docs/session/` (every session + post-compaction).
- PreCompact reset is ABSOLUTE, mode-independent — compaction empties the real context, every per-scope store restarts from zero.
- An MCP server without `docs/mcp/{server}.md` triggers nothing (no error, no noise).
- **Fail-open hooks, screaming diagnostics** — opposite roles, never merged.
- **Frozen engine, stacking sources**: any extension is a pure module + adapter/shell, never a core modification.
