---
mode: "smart"
threshold: 30
rules: [{"pattern":"wrap-up-touch.js","scope":["wrap-up-pure.max_touched","memory-store-pure.statestores","touched-","catch","onerror","log.hookerror","hook-error","ctxroute-hooks.log","hook-trace"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}}]
---
# wrap-up-touch.js — which files the SESSION wrote (option `wrapUp`) (2/2)
⚠️ **BOUNDED** (`wrap-up-pure.MAX_TOUCHED`, 1000): past it the list stops growing and says `complete: false`, so a judge widens instead of trusting a cut list. Unchanged record (a file written twice) ⇒ no disk write. The store is ONE line of `memory-store-pure.stateStores()` (`touched-`, turn lock): purged at compaction, evicted with the durable class.
⚠️ MUTE BY CONTRACT, FAIL-OPEN: no stdout, exit 0. A lost write costs a judge one file, never a broken action.
⚠️ **A FAILURE IS JOURNALLED AND STAYS FAIL-OPEN** (2026-10-04, K): the shell's `catch` and the stdin `onError` call `log.hookError('wrap-up-touch', err)` ⇒ one `hook-error` line in `state/ctxroute-hooks.log`, nothing to the agent, exit 0; `logging.level: "debug"` adds a `hook-trace` line of what it decided. 🛑 IF you add a `catch` here, it MUST call `log.hookError` — a silent `catch` is exactly the defect K closed.
