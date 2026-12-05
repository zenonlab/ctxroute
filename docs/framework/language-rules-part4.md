---
mode: "once"
rules: [{"pattern":"hooks/docs","scope":["[\"-cwd\"]","command","commandcwd"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"docs/session","scope":["[\"-cwd\"]","command","commandcwd"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"docs/mcp","scope":["[\"-cwd\"]","command","commandcwd"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"docs/framework","scope":["[\"-cwd\"]","command","commandcwd"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"ctxroute-config","scope":["[\"-cwd\"]","command","commandcwd"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}}]
---
# The ctxroute language — derived from the CODE (4/11)
⚠️ **"REPLACES" is ABSOLUTE, and on all three axes** — including the payload keys the filters
exclude by default (㊿ is their DEFAULT universe, never a floor). It was NOT, for one day: a
whitelist widened the trigger and left `scope`/`exclude` blind, so one declaration meant two
things depending on which axis read it. 780 divergences, found by the model, not by a test.
And `cwd` — the parameter that separates "I work here" from "I quote this" — is a declared key
like any other, so `["-cwd"]` reaches it.
🛑 **A shell gesture carries THREE facts, not one**: the raw text (`command`) · the directory a
`cd X && …` designates (`commandCwd`) · the paths that `cd` RECONSTRUCTS, gluing that directory to
