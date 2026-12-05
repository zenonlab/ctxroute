---
mode: "smart"
threshold: 30
rules: [{"pattern":"ctxroute","exclude":["explain.js","ctxroute/docs/","ctxroute-config.json","NOSKILL"],"keys":{"match":["-command","-commandPaths"]}}]
---
# ctxroute-skill-rest (1/29)
## THE VOCABULARY — a closed boolean base, one word per concept, never a synonym
1. **What this is**: a declarative language (DSL) for TRACEABLE context-injection workflows. You DESCRIBE when knowledge must appear; the machine injects it, predictable and explainable.
2. **Single primitive**: DECIDABLE event → injection. The engine's SOURCES are exactly the `source-adapters.js` registry ids: `file` · `mcp` · `skill` · `tool`. Extending = 1 pure source + 1 adapter, the core never moves.
2bis. `docs/session/` is NOT a matching source — `session-inject.js` delivers it once to EVERY context that starts (SessionStart/PostCompact AND SubagentStart, 2026-10-07), consulting no cadence. Its 5th-corpus rules: `validateSession` admits `note` + the settings whose registry `atStart` is `true` (today `category`, identity words only), refuses every other key WITH its reason; the cascade stage is `defaults.session`; the shared shell learns its harness from `--harness`.
2ter. **Ambition = multi-harness industry standard**: pure engine with no dialect (CI-gated) + shared cores (`pretool-core`/`guard-core`) + thin shells per harness (~15 lines of emit). New harness = measure its dialect first (doc-first + a real captured payload), reuse gates if identical, else write a shell — never a copy, never a harness-`if` in the core.
More of this doc arrives when a gesture names its subject: `ctxroute-skill-rest-part2.md` to `ctxroute-skill-rest-part29.md`.
