---
mode: "smart"
threshold: 30
rules: [{"pattern":"ctxroute","exclude":["explain.js","ctxroute/docs/","ctxroute-config.json","NOSKILL"],"scope":["mcp__","driftunit","declfor","config","mutate","includeonly","mutation.yml"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"],"match":["-command","-commandPaths"]}}]
---
# ctxroute-skill-rest (8/29)
   - The 3 TRIGGERS, disjoint semantics, never merged: `match` = PATH substring · `rules` = per-entry match · `tool` = EXACT tool name (WebFetch/WebSearch included; a future tool needs zero code). An MCP doc has NO trigger key: its PATH `docs/mcp/{server}[/{tool}].md` is the trigger, and `mcp:` in a frontmatter is REFUSED with that redirection.
9. **Honest**: covers 100% of the decidable-that-acts; "finding the unknown" stays with RAG. Ultimate goal: eliminate toil — learn once, never re-explain. Work is one-time capex, the asset is eternal.
## EXTENSION CONTRACT (invariants of ANY new primitive/source)
1. **UNIQUE vocabulary**: reuse `match`/`scope`/`exclude`/`mode`/`threshold`/`driftUnit` — never a synonym.
2. **ALL grains, from day one**: a dimension ships COMPLETE (e.g. MCP = server AND tool AND sub-tool) — one grain less betrays the language.
3. **4-authority cascade** on every setting, total fallback at every stage — never fewer stages. A source POSES, it never resolves (empty entry ⇒ empty decl). The signature stays `declFor(fm)` — frontmatter only, never `config`, or the double resolution reopens.
4. **MECHANICAL injection of the knowledge itself** (body read live from its single source), never a pointer hoping the agent obeys.
5. **Schema FIRST**, then a PURE source + adapter (the core never moves), mirrors (`mutate`/`includeOnly`/`mutation.yml`/dep-cruiser), re-mutation 100%, doctor probe + negative-check, injectable doc + skill (FILE-MAP entry).
