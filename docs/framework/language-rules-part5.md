---
mode: "once"
rules: [{"pattern":"hooks/docs","scope":["commandpaths","-command","commandcwd","defaults.{file|mcp|skill|tool}"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"docs/session","scope":["commandpaths","-command","commandcwd","defaults.{file|mcp|skill|tool}"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"docs/mcp","scope":["commandpaths","-command","commandcwd","defaults.{file|mcp|skill|tool}"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"docs/framework","scope":["commandpaths","-command","commandcwd","defaults.{file|mcp|skill|tool}"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"ctxroute-config","scope":["commandpaths","-command","commandcwd","defaults.{file|mcp|skill|tool}"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}}]
---
# The ctxroute language — derived from the CODE (5/11)
**every following word** (`commandPaths`). The last two are DERIVED by us and named like any key.
⇒ a project name merely QUOTED after a `cd` becomes a path OF that project and triggers its skill.
**A project entry writes `keys: {match: ["-command", "-commandPaths"]}`** — citing stops injecting,
working in it still injects. `-command` alone is NOT enough. The directory is a PREFIX of every
reconstructed path, so dropping `commandCwd` alone changes nothing.
🛑 **`defaults.{file|mcp|skill|tool}` carries `scope`/`exclude`/`keys`**: write there what holds for a
whole category instead of repeating it per entry. `match` is out — the only operator that CREATES an
injection. **One rule, both levels: at least one `-` ⇒ you ADJUST · only bare names ⇒ you REPLACE.**
