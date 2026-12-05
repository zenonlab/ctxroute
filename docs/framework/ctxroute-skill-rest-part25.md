---
mode: "smart"
threshold: 30
rules: [{"pattern":"ctxroute","exclude":["explain.js","ctxroute/docs/","ctxroute-config.json","NOSKILL"],"scope":["none","allow","deny","additionalcontext","confirm","enforce","doc-write-guard"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"],"match":["-command","-commandPaths"]}}]
---
# ctxroute-skill-rest (25/29)
## Mechanism invariants
- **0-HUMAN everywhere**: the machine decides the DECIDABLE (fail-closed gates), an agent decides the HEURISTIC (on-demand), the human never in the loop.
- **THREE decisions, never four**: `none`·`allow`·`deny`. Injection informs by default; `enforce: true` is the declared exception that refuses the action (a PreToolUse's `additionalContext` arrives next to the tool RESULT — an injection cannot prevent the action it targets, only the next one; only `deny` does that). `ask`/`confirm` are PERMANENTLY removed (anti-0-human). This is a GUARDRAIL, not security — fail-open, protects from a distracted agent, never an adversary.
- **ANTI-LOOP = ALTERNATION**: a refusal is never followed by a refusal for the SAME ACTION (never per-document — two `enforce` docs in antiphase would otherwise refuse forever, each honouring "never twice in a row" alone). No mode is forbidden; `enforce` follows the cadence.
- **`doc-write-guard`** (PostToolUse) blocks on an invalid doc — a write corrector, not an action blocker.
- **One truth, one place**: a doc carries its knowledge AND cadence (frontmatter); the JSON is global/user only.
- **Frontmatter ONLY in what we control 100%**: our own docs, yes; a harness file (skill, MCP server registration) → OUR global JSON, referenced by name — cross-harness portability forbids config living in a third party's file.
