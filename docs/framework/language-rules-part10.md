---
mode: "once"
rules: [{"pattern":"hooks/docs","scope":["response","cost"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"docs/session","scope":["response","cost"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"docs/mcp","scope":["response","cost"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"docs/framework","scope":["response","cost"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"ctxroute-config","scope":["response","cost"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}}]
---
# The ctxroute language — derived from the CODE (10/11)
name can ever collide with it. It narrows, it never triggers — pair it with `tool` (or an MCP doc's path).
⚠️ `enforce: true` + `response` is refused: an action that already ran cannot be refused, and an answer is
content no one controls. One action ticks the `smart` drift ONCE, never again after the answer.
## Reacting to what the engine has delivered — `cost`
`cost: {"gesture": N, "session": M}` (inline JSON, one line, at least one level) keeps a doc out until the volume
delivered crosses a level, then delivers it with one line of figures. The volume excludes the docs that watch it.
A third level, `"share": "N%"`, compares the volume since the last compaction to the compaction window; an unknown window crosses nothing.
🛑 It only ever ADDS a doc: what the others receive never changes, and without it nothing is measured. It narrows,
it never triggers, but it does bound a wildcard: `tool: ["*"]` is accepted with it.
