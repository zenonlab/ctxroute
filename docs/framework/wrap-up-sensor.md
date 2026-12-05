---
match: wrap-up-sensor
mode: smart
threshold: 30
---
# mods/wrap-up-sensor — Claude Code's context sensor (option `wrapUp`) (1/2)
🔑 **A Claude Code MOD** (plugin with `hooks/hooks.json` → `modules`), listening to `session.measure`: the engine pushes it after each main-thread turn with `context.percent` (types of Claude Code 2.1.289: "compare them with your own threshold here"). When the fill moved, it hands `{ session_id, cwd, context }` to `src/hooks/wrap-up-observe.js` through `$.process.run`, UNAWAITED.
🛑 **IT OBSERVES, IT NEVER DECIDES**: no threshold, no switch here — a threshold read in the mod is a second copy of a setting. It always returns `next(e)` unchanged.
🛑 **THE DOOR IS FOUND FROM THE PLUGIN'S OWN FOLDER** (`$.plugin.root` + `/../../src/hooks/wrap-up-observe.js`): IF you move the mod out of `<ctxroute>/mods/`, that path breaks — change both together.
⚠️ **Op hooks answer `{ value }`** in the test kit (`session.id`, `session.cwd`, `process.run`); `session.measure` needs a bottom answer `{ changed }`. Cells: `claude plugin test mods/wrap-up-sensor` (zero model, zero token) · `claude plugin validate mods/wrap-up-sensor`.
⚠️ **Installing it is a declared gesture**, never automatic: `claude --plugin-dir <ctxroute>/mods/wrap-up-sensor`, or `CLAUDE_CODE_PLUGIN_DIRS` in the `env` of `~/.claude/settings.json`, or a folder marketplace install. Mods need Claude Code ≥ 2.1.287.
More of this doc arrives when a gesture names its subject: `wrap-up-sensor-part2.md`.
