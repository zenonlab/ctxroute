---
rules: [{"pattern":"session-inject.js","scope":["ctxroute"]},{"pattern":"session-inject.test.js","scope":["ctxroute"]},{"pattern":"sources-session.test.js","scope":["ctxroute"]}]
mode: smart
threshold: 30
---
# session-inject.js / sources/session.js — SESSION gate (LIVE 2026-07-17, sub-agents 2026-10-07) (1/2)
⚠️ `session-inject.js` = SISTER gate of doc-inject.js: injects docs/session/*.md into EVERY context that STARTS — the main session (SessionStart: startup/resume/clear/compact) AND every sub-agent (SubagentStart, 2026-10-07) — the "CLAUDE.md managed by the framework". NEVER merge it with doc-inject.js (different events/contracts).
🔑 **WHO receives a doc is its `category`** (identity only: `role:main`, `role:subagent`, `type:<x>`), resolved by gate.js through the SAME cascade as every corpus, with its own `defaults.session` stage. The source only POSES each declaration (`admits`); the shell derives the identity from the payload through the profile its wiring names. 🛑 IF you wire this shell on a harness, you MUST pass `--harness <id>` (a key of `harness-profile.IDENTITY`): without it no identity is known and every identity-restricted session doc reaches NOBODY (fail-closed, silent on purpose — never a leak).
🛑 **IT ANSWERS UNDER THE EVENT IT RECEIVED** (`hook_event_name`, echoed; absent ⇒ `SessionStart`): a harness ignores context filed under another event's name.
⚠️ A sub-agent's queue is its OWN (`scopeId(session_id, agent_id)`), so a deferred chunk reaches THAT sub-agent at its next tool call, never the main agent.
⚠️ The header comment once called a filter here "a speculative feature": that comment WAS the defect (`category` shipped to 4 corpora on 22/09 and skipped this one). A word of the language missing from one corpus is a hole, not YAGNI — the symmetry gate now covers this corpus (part ①bis).
⚠️ NO CADENCE, NO dedup: reinjection after compaction is the POINT. Do not "optimize" by adding a once/smart here.
More of this doc arrives when a gesture names its subject: `session-gate-part2.md`.
