---
mode: "once"
rules: [{"pattern":"hooks/docs","scope":["servers","filtermode","filterlist","defaults.{source}"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"docs/session","scope":["servers","filtermode","filterlist","defaults.{source}"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"docs/mcp","scope":["servers","filtermode","filterlist","defaults.{source}"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"docs/framework","scope":["servers","filtermode","filterlist","defaults.{source}"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"ctxroute-config","scope":["servers","filtermode","filterlist","defaults.{source}"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}}]
---
# The ctxroute language — derived from the CODE (7/11)
is the wrong door: it never sees what an MCP tool or a non-POSIX shell does. The operator that sees
every parameter is `scope`, and it never fires alone — so pair it with a trigger that depends on no
path. Enumerating tools stays possible but goes silent the day a shell or an MCP is added.
⚠️ **A skill is filtered by the SAME words as a doc** — `scope`/`exclude` apply to it too, on its
file dimension AND its `servers` one. The line above lists what TRIGGERS a skill; it does not list
what NARROWS it. Not knowing this makes a perimeter look unfixable when it is merely unwritten.
⚠️ **There is also a global, per-TARGET filter** (`filterMode`/`filterList` in the config, with a
`defaults.{source}` stage) — "never inject on these tools/servers" is a config question, not a
