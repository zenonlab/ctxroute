---
mode: "smart"
threshold: 30
rules: [{"pattern":"ctxroute","exclude":["explain.js","ctxroute/docs/","ctxroute-config.json","NOSKILL"],"scope":["driftunit","turn","lib.scopeid","session_id","agent_id"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"],"match":["-command","-commandPaths"]}}]
---
# ctxroute-skill-rest (4/29)
4. **Not Turing-complete, ON PURPOSE**: the parallel is SQL/CSS/a routing table, never bash. We never ship one grain less than the grammar allows; the uncrossable wall is arbitrary computation/heuristics.
5. **Cadence = ONE axis** "re-inject after N ticks": `dumb`=0 · `smart`=N · `once`=∞ (compaction is the only true emptying; in between = dilution). `driftUnit` (`tool`|`turn`) is the tick's unit, degenerate outside `smart`. Guardrail → `dumb`, project knowledge → `once`, `smart` = a middle to use sparingly.
5bis. **AGENT DOCTRINE = CONTEXT**: master and EACH sub-agent are totally distinct contexts ⇒ distinct injection state per agent. Store key = `lib.scopeId(session_id, agent_id)` — NEVER `session_id` alone (shared master/sub-agents by harness contract on both Claude Code and Codex ≥0.146.0; without `agent_id` = the historical, session-only key, for backward compat). Founding hole (closed): keyed on session alone, sub-agents never received `once` skills, consumed by the master.
6. **Config = ownership**: frontmatter ONLY in what we control 100% (our docs); a HARNESS file (skill, server) → registry in OUR JSON. Condition for cross-harness portability.
