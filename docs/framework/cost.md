---
rules: [{"pattern":"cost-pure","scope":["ctxroute"]},{"pattern":"cost-wiring","scope":["ctxroute"]},{"pattern":"costPure","scope":["ctxroute"],"keys":["file_path","command","content","new_string","old_string"]},{"pattern":"cost-crossed","scope":["ctxroute"],"keys":["file_path","command","content","new_string","old_string"]}]
mode: smart
---
# `cost` — a doc that reacts to what the engine has delivered (2026-11-09) (1/3)
🔑 **`cost: {"gesture": N, "session": M}` keeps a doc out until the volume delivered crosses a level, then delivers it with one line of figures.** `gesture` = this action, `session` = since the last compaction, in CHARACTERS (the only unit the engine knows exactly); `share` = a part of the compaction window (`cost-part3.md`). One level crossed (strictly) suffices. A SETTING in `frontmatter.settingRegistry()`, cascade entry > `defaults.{source}` > framework `null`, NO global stage.
🛑 **THE ENGINE PUBLISHES, THE AUTHOR REACTS.** Absent everywhere = nothing is measured, nothing is written, the delivery is unchanged to the byte. Present = other docs are delivered exactly as without it: it can only ADD a doc, never remove one. If you make it reduce a delivery, you break the product's guarantee.
🛑 **A WATCHER IS NOT COUNTED IN WHAT IT WATCHES.** `gate.decide` first runs the decision WITHOUT the watchers to get the volume, then decides again with the awake ones. If you count a watcher's own size, its level moves when it wakes up and two watchers depend on each other's order.
🛑 **IF YOU ADD A LEVEL, YOU MUST** add it to `cost-pure.LEVELS()`, to `reading` in `gate.decide`, to `VALID.cost` and `FRAMEWORK.cost` in `cadence-spec.js`, to the schema's `cost`. The model never reads `LEVELS()`.
⚠️ **The line sits BEFORE `[source:`** of the watcher, and only a delivered watcher carries it: a doc that wants no figure has no form to say so, on purpose.
More of this doc arrives when a gesture names its subject: `cost-part2.md` to `cost-part3.md`.
