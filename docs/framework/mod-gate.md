---
match: [ctxroute-gate, mod-endpoint.js, http-mod-lane.test.js, mod-endpoint.test.js]
mode: smart
threshold: 30
---
# mods/ctxroute-gate — the gate in ONE whole answer on Claude Code (2026-10-23) (1/3)
🔴 **WHY IT EXISTS, MEASURED**: a settings hook is capped at 10,000 c per output, so the gate is N frames — and when several frames REFUSE one call, Claude Code keeps ONE refusal reason (undocumented, measured over 1,576 refusals: never two chunks of one document). An `enforce` document larger than a frame reached the agent as its LAST chunk only. A mod answers a tool call with ONE string: `{ deny }`, or `context` read after the result — whole up to Claude Code's wall, 100,000 c (`MOD_OUTPUT_BUDGET.claudeCode`, documented AND measured 2026-10-26: 100,000 whole on both answers, 120,000 `context` spilled to a file).
🛑 **THE CAPACITY IS NOT A SETTING** (operator decision, 2026-10-26): it is the harness's wall, nobody can move it, and spending less of it only delays knowledge. A config key for it was built and removed the same day.
🔑 **ONE ENGINE, A THIN SHELL**: the mod POSTs the PreToolUse payload to the daemon's `/mod` route, which runs the SAME `handle()` path as the frames with three declared differences — one frame, the mod's budget, the `modOutput` dialect. The mod decides NOTHING.
🔑 **THE FRAMES FALL SILENT BY TAKE-OVER, NOT BY A SWITCH**: mods run before settings hooks, and `/mod` ends with `carryover.takeOver` — the frames of that `tool_use_id` see it harvested and answer nothing. 🛑 NEVER `markHarvested` here: `observe` refuses a single frame, so it would find no entry and silently do nothing (a `dumb` doc went out twice, `http-mod-lane.test.js` ③).
More of this doc arrives when a gesture names its subject: `mod-gate-part2.md` to `mod-gate-part3.md`.
