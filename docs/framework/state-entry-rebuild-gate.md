---
rules: [{"pattern":"state-entry-rebuild-budget.json","scope":["ctxroute"]},{"pattern":"no-rebuilt-state-entry.yml","scope":["ctxroute"]},{"pattern":"state-entry-rebuild-gate.test.js","scope":["ctxroute"]},{"pattern":"state-entry-rebuild-pure.js","scope":["ctxroute"]},{"pattern":"state-entry-rebuild-pure.test.js","scope":["ctxroute"]}]
mode: smart
threshold: 41
---
# state-entry-rebuild — A RECORD IS PROPAGATED, NEVER REBUILT BY LITERAL (1/3)
🛑 **THE CLASS IS NOT "this field was forgotten". It is: REBUILDING A RECORD FIELD BY FIELD SILENTLY DROPS EVERY FIELD ABSENT FROM THE LIST.** The literal asserts *here is the whole entry now* — an assertion about fields its author never considered — and nothing goes red: the shape stays valid, the suite stays green, whatever lived in a dropped field is gone.
🔴 **PAID TWICE HERE, BOTH UNDER A COMPLETE GREEN.** ① `sources/skill.js`: `skillRules` rebuilt its rule field by field ⇒ `keys` was born INERT on 8 fleet entries out of 8, with its schema, its validator, 959 tests and 100 % mutation. ② `gate.js` (2026-08-23): the foreign-action branch rebuilt a smart doc's entry as `{ seen, sinceLastCall: n + 1 }` and dropped `denied` — the flag that carries *a block is NEVER followed by a block* — so a refused gesture was refused a SECOND time. **28 of 1,024 decisions diverged from the independent model, all one-directional, and the three conditions (`enforce` + `smart` + driftUnit `tool`) were met in production.**
⚠️ **THE CURE IS THE SPREAD, and it is structural**: `{ ...entry, field: newValue }` keeps the record's shape OPEN, so a field added tomorrow survives by CONSTRUCTION instead of being born inert. The rule clears an occurrence the moment a spread appears anywhere inside the literal — a gate must be satisfiable by the RIGHT gesture, or it teaches people to silence it.
More of this doc arrives when a gesture names its subject: `state-entry-rebuild-gate-part2.md` to `state-entry-rebuild-gate-part3.md`.
