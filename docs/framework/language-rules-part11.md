---
mode: "once"
rules: [{"pattern":"hooks/docs","scope":["deny","enforce"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"docs/session","scope":["deny","enforce"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"docs/mcp","scope":["deny","enforce"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"docs/framework","scope":["deny","enforce"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"ctxroute-config","scope":["deny","enforce"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}}]
---
# The ctxroute language — derived from the CODE (11/11)
## Cadence
`dumb` = every action · `once` = once, reset at compaction · `smart` = plus re-injection after `threshold`. ⚠️ `threshold` is DEAD outside `smart`, and no gate says so. `enforce: true` ⇒ `deny`; a block is never followed by a block. `enforce` exists because intent is only observable AT the real call — no harness exposes it sooner. It denies THAT call once, then steps aside: the retry always passes.
`gap: {"chars": N, "share": "N%"}` makes a RE-delivery also wait for that much volume since the last one. `tiers: [{"share": "N%", ...}]`: the highest share reached replaces `mode`/`threshold`/`driftUnit`/`gap`/`enforce`. A tier may say `enforce: "lock"`: every gesture it bites is refused, no alternation, until compaction. No window, no effect.
⚠️ **The injection lands AFTER the action** it targets (it protects the next one); only `enforce` stops one. Fail-open gate = a guardrail, never a security boundary.
⚠️ **A perimeter is proven by a REAL SPAWN**: 1 positive case + 1 negative one (a homonym from another project → silence). Never on trust.
