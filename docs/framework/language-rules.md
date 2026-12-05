---
match: ["hooks/docs","docs/session","docs/mcp","docs/framework","ctxroute-config"]
mode: "once"
enforce: true
note: "delivered WHOLE at the first gesture on a doc or a perimeter, once per context, main agent AND sub-agents; it was a session doc until 2026-10-24 (paid by every session, sub-agents never got it)"
---
# The ctxroute language — derived from the CODE (1/11)
🛑 **Authority = `src/sources/file.js` · `src/gate.js` · `src/frontmatter.js`. A doc that contradicts them is wrong** (2 false statements were born that way). Settle any doubt with `node tools/explain.js --doc <name> --tool X --input '{...}'` — never by re-reading prose, never by re-implementing the engine.
⚠️ **The `AUTO` blocks below are GENERATED from the code** (`node tools/language-doc.js --write`) and a gate fails if they drift. NEVER edit them by hand. The rest is prose: judgement, not facts — hence unverifiable by a machine, hence it must state NEITHER a value NOR a behavior.
## Vocabulary (CLOSED)
## What each trigger SEES
`match` = substring over the PATHS + the POSIX shell command (`Bash`) + `apply_patch` — **never** all params · `rules` = same, per entry · `tool` = EXACT name (`===`); the wildcard is RED without `scope`/`exclude`. An MCP doc has no trigger: it starts from its PATH `docs/mcp/{srv}[/{tool}].md`. A skill starts from `config.skills` (`match`/`rules` + `servers` + `tool`). A `git ` command is ignored.
More of this doc arrives when a gesture names its subject: `language-rules-part2.md` to `language-rules-part11.md`.
