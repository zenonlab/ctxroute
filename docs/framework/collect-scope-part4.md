---
mode: "smart"
threshold: 30
rules: [{"pattern":"collect-scope-pure.js","scope":["tool_use_id","lookup"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"collect-scope.test.js","scope":["tool_use_id","lookup"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}}]
---
# collect-scope-pure.js — the corpus is COLLECTED once per ACTION, never per frame (4/4)
🛑 **FAILS TOWARDS MORE WORK, NEVER TOWARDS STALE KNOWLEDGE**: no table, no `tool_use_id`, an
eviction, or a non-object accumulator ⇒ COLLECT. A `null` from `lookup` can never mean "there is
nothing to serve".
🔴 **TWO CEILINGS, WHICHEVER BITES FIRST: 64 entries AND 32 Mi body characters (2026-11-26).** The
note said "tens of KB" per entry; MEASURED, one holds the WHOLE parsed corpus (4.54 M characters,
8.5 MB of heap), so 64 pinned ~550 MB in the production daemon for ever. 🛑 If you change what an
accumulator holds, re-measure `weightOf`; the YOUNGEST entry is never evicted.
🛑 **AN INVERTED CONDITION HERE WOULD SERVE ONE ACTION'S DOCUMENTS TO ANOTHER, silently** — which is
why the decision is PURE and mutated, and not in the I/O shell where Stryker never looks.
