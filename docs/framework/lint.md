---
rules: [{"pattern":"lint-corpus","exclude":["node_modules"]},{"pattern":"lint.js","scope":["ctxroute"],"exclude":["node_modules"]},{"pattern":"lint.test.js","scope":["ctxroute"],"exclude":["node_modules"]}]
mode: smart
threshold: 30
rank: 556
---
# lint.js / lint-corpus.js — FLEET audit (the framework audits itself) (1/3)
⚠️ `doctor.js` watches the ENGINE ("am I still injecting?"), this lint watches the FLEET (~400 docs, ~780 rules, 16 MCPs — order of magnitude, never an exact count: a carved number drifts). DISJOINT roles, never merged.
⚠️ `lint.js` = PURE (gate `lint-must-stay-pure`), `lint-corpus.js` = the ONLY I/O point. NORMALIZATION lives in the shell; the core ignores where a trigger comes from. NEVER lift the notion "targeted by a rule" into it.
⚠️ **RULE SOURCE = THE FRONTMATTERS, PERIOD (27/07/2026)**: `lint-corpus.js` reads `rulesFromCorpus(readCorpus(DOCS))`. It used to read `protected-paths.json` — leaving it would have RESURRECTED the double write sideways (the lint demanding a JSON entry for every new doc). **NEVER rewire an EXTERNAL rule source into it**: that reintroduces the "ghost rule" class (a rule targeting a deleted .md), today EXTINCT BY CONSTRUCTION — a trigger lives IN its doc. Sealed by `lint-corpus.test.js` case 5 (rule without doc = inexpressible) AND case 3 (doc without trigger = DEAD, even if targeted by the JSON) — both go red if an external source comes back. ⚠️ Case 3 was INERT until 09/08/2026: it asserted a rule count that the FRONTMATTER produced, so it stayed green even when deleting the targeted code.
⚠️ Unreadable fleet (missing folder) ⇒ empty corpus ⇒ the PROBE below decides (exit 2). NEVER a raw stack trace: a diagnostic screams cleanly.
⚠️ `validate()` (frontmatter.js) is the ONLY authority on "sane declaration?". The lint DELEGATES, NEVER re-judges: 2 codes for 1 judgment = guaranteed divergence.
More of this doc arrives when a gesture names its subject: `lint-part2.md` to `lint-part3.md`.
