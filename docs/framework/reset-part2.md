---
mode: "smart"
threshold: 30
rules: [{"pattern":"ctxroute-reset.js","scope":["plan-","--inv-…","agent_id"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"store-purge-gate.test.js","scope":["plan-","--inv-…","agent_id"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}}]
---
# ctxroute-reset.js — PreCompact: the ONLY real context flush (2/3)
⚠️ **PURGING THE QUEUE IS CORRECT, not a loss**: compaction empties the real context, so what was waiting to reach it no longer has a destination and the docs will be re-decided from scratch by the cadence. Keeping the queue would deliver the END of a document whose BEGINNING has disappeared — an unreadable fragment.
⚠️ **`plan-` is ALWAYS swept by PREFIX**, never by exact path: its key carries an invocation suffix (`--inv-…`) that a targeted deletion would never find.
⚠️ **PER-AGENT SCOPE**: compaction INSIDE a sub-agent (`agent_id` present) = targeted purge of ITS scope; master compaction = purge by session prefix, sub-agents included. Worst-case fail-open = one reinjection too many, never a frozen state.
