---
mode: "smart"
threshold: 30
rules: [{"pattern":"wrap-up-stop.js","scope":["reason","<scope>.md","max_reports","disk-writers.json","messagefile","catch","onerror","log.hookerror","hook-error","ctxroute-hooks.log","hook-trace"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}}]
---
# wrap-up-stop.js — END OF TURN: refuses to stop until the judges pass (option `wr… (2/2)
⚠️ **A REASON THAT OVERFLOWS IS NEVER CUT SILENTLY**: the head goes in `reason` with the path of the full report (`state/wrap-up-reports/<scope>.md`, one per scope, at most `MAX_REPORTS` = 64 kept, coldest evicted in the same gesture — declared in `disk-writers.json`).
⚠️ `showNotification: false` silences the human notices, NEVER the refusal itself. `messageFile` resolves next to the CONFIG file; unreadable ⇒ default message + the human is told.
⚠️ Codex has no shell here: its hooks carry no context fill, so there is nothing to judge on (`doctor --harness` says so). A Codex port would reuse this file's core calls with its own dialect, never an `if` here.
⚠️ **A FAILURE IS JOURNALLED AND STAYS FAIL-OPEN** (2026-10-04, K): the shell's `catch` and the stdin `onError` call `log.hookError('wrap-up-stop', err)` ⇒ one `hook-error` line in `state/ctxroute-hooks.log`, nothing to the agent, exit 0; `logging.level: "debug"` adds a `hook-trace` line of what it decided. 🛑 IF you add a `catch` here, it MUST call `log.hookError` — a silent `catch` is exactly the defect K closed.
