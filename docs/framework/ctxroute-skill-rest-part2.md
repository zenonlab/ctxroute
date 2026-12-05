---
mode: "smart"
threshold: 30
rules: [{"pattern":"ctxroute","exclude":["explain.js","ctxroute/docs/","ctxroute-config.json","NOSKILL"],"scope":["[\"a\",\"b\"]","[[\"a\"],[\"b\"]]","perimeter","language-completeness.test.js"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"],"match":["-command","-commandPaths"]}}]
---
# ctxroute-skill-rest (2/29)
3. **Matching = a CLOSED BOOLEAN BASE**: `match` = OR (at least one pattern present) · `scope` = AND between axes, two forms (`["a","b"]` = OR, `[["a"],["b"]]` = AND of ORs, mixed REFUSED) · `exclude` = ∀¬ over ALL params ∪ the triggering context (a true "for all", never evaluated per-candidate — a per-candidate negation is bypassable by how an action is phrased). We never add a 4th connective: the base is closed, a new word would be a synonym (anti-synonym law, precedent `perimeter` deleted). Exact expressiveness (`language-completeness.test.js`): 128/256 conditions, characterized as `{f | f(empty action)=false}` — complete up to the one structural wall "nothing injects on nothing" (§3bis, a feature not a hole).
3bis. **Load-bearing wall: decidable, NEVER heuristic.** We only inject on FACTS (tool called, file touched, perimeter crossed) — never guess intent, zero embeddings. The action is a perfect, decidable proxy of intent; you can always answer "why did this inject?".
