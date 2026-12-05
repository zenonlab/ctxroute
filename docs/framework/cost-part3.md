---
rules: [{"pattern":"cost-pure","scope":["ctxroute"]},{"pattern":"cost-wiring","scope":["ctxroute"]},{"pattern":"costPure","scope":["ctxroute"],"keys":["file_path","command","content","new_string","old_string"]},{"pattern":"cost-crossed","scope":["ctxroute"],"keys":["file_path","command","content","new_string","old_string"]}]
mode: "smart"
---
# `cost` — a doc that reacts to what the engine has delivered (2026-11-09) (3/3)
🔑 **`share: "N%"` (2026-12-03, § O) = the volume since the last compaction, as a part of the compaction window.** One notation, `0 < N <= 100`, decimals allowed; anything else is refused by `formError`. The reading line then says `(N% of the compaction window)`.
🔑 **The window** = what the sensor `mods/wrap-up-sensor` last observed (`wrap-up-` record, `observation.window`, in TOKENS, the compaction wall) × `harness-profile.CHARS_PER_TOKEN[harness]` (Claude Code 2.07, measured). `pretool-core.readMeter` computes it (`windowOf`); the SHELL hands the ratio as `charsPerToken`, like `identity`.
🛑 **AN UNKNOWN WINDOW CROSSES NOTHING**: no sensor record, or a harness with no measured ratio ⇒ `share` is `null` and a `share` level stays asleep. Never a default window, never a guessed ratio: a wrong one moves every level of every agent in silence.
⚠️ The sensor record is written when `wrapUp` is on OR when a `cost-` record exists (`wrap-up-observe.record`), so declaring a volume word is enough to get the window.
🔑 **`gap`/`tiers`/`"lock"` read the share BEFORE the action** (`gate.decideOver`, `volume`); every rhythm read goes through `rhythm()`, one `tiers` resolution per doc per action. A `gap` or `tiers` doc writes its state even in `dumb` (`at`, `seen`). `"lock"` is delivered with each refusal and ends only by compaction: each refused gesture fills the context, so it terminates; its `scope`/`exclude` are the way out.
✅ Judges: `cost-pure.test.js` (share cells) · ⑦ of `cadence-differential` (window axis `undefined/null/0/50`) · `pressure-meter.test.js` ⑤ (real `doc-inject.js` spawn, seen red without the ratio).
