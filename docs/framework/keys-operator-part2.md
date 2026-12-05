---
mode: "smart"
threshold: 34
rules: [{"pattern":"keys-operator.test.js","scope":["validate","-command","commandcwd","commandpaths"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}}]
---
# keys-operator.test.js — the CONTRACT of `keys` (the "WHERE to look" axis) (2/3)
✅ **THE MIXED FORM IS ADMITTED SINCE 2026-08-20, AND THE REFUSAL WAS THE HOLE.** Reading rule, decidable by looking: **at least one `-` present ⇒ you ADJUST the default universe (minus the removals, plus the bare names) · no `-` at all ⇒ the list REPLACES the universe.** Before, "the default PLUS this key" was writable only by re-enumerating the whole universe by hand — an ENUMERATION, hence born stale: the day the profile gains a key, the entry stops following it IN SILENCE (class ㊽, reintroduced by a well-meaning validator). The old argument ("nobody can decide what the author meant") only held while the rule was UNWRITTEN.
⚠️ **What stays refused is what NAMES NOTHING**: a bare `-`, an empty list. A mute entry is indistinguishable from a forgotten one.
⚠️ **AN EMPTY LIST IS INERT, never a whitelist of nothing** — decision of 19/08 KEPT, but now STATED instead of falling out of the arithmetic (0 removals === 0 entries). `validate` refuses it, but a hand-edited config is never validated.
🔴 **`-command` NO LONGER MEANS "blind to the command" (2026-08-20)**: it drops the raw TEXT and keeps the facts DERIVED from it — the directory a `cd X && …` designates (`commandCwd`) AND the paths that `cd` reconstructs word by word (`commandPaths`). Measured: reading it as "blind" destroyed **47.7 % of real work**.
