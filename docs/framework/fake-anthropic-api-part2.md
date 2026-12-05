---
mode: "smart"
threshold: 30
rules: [{"pattern":"fake-anthropic-api.js","scope":["done","write","argv[3]"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"wrap-up-claude-code.test.js","scope":["done","write","argv[3]"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}}]
---
# fake-anthropic-api.js + wrap-up-claude-code.test.js — the REAL harness, a FAKE m… (2/2)
⚠️ **THE SCRIPT READS ONLY THE LAST USER MESSAGE**: tool result ⇒ `DONE` · "create the file" ⇒ a `Write` on `argv[3]` · anything else ⇒ `OK`. IF you add a scenario, add a branch keyed on a fact of the request, never on a call count (Claude Code may add side requests).
⚠️ Skipped VISIBLY (stderr) without a Claude Code CLI >= 2.1.287 on PATH, so CI without the CLI stays green for a stated reason. Seen RED: with the write recorder sabotaged, the recorded-files cell fails.
