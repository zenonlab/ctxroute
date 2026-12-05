---
match: [language-spec.js, spec-differential.test.js]
scope: [ctxroute]
mode: smart
rank: 512
---
# language-spec.js — THE INDEPENDENT MODEL (the only judge of SEMANTICS) (1/6)
🛑 **THIS IS NOT THE ENGINE, AND IT MUST NEVER BECOME IT.** It is the definition of what the language MUST do, in quantifiers: `trigger` = **∃** over the candidates · `scope` = **∃** over the params (AND between groups) · `exclude` = **∀¬** over params ∪ context. `spec-differential.test.js` confronts this model with the REAL engine, **exhaustively**.
🔴 **REASON FOR EXISTING: every other test calls the engine, so they prove what it DOES, never what it SHOULD DO.** When the semantics were wrong, they were wrong on both sides and everything stayed green — ㊵ (scope blind to the 16 MCPs), ㊴ (operators ignored on one dimension), ㊼ (`exclude` existential therefore bypassable). Three sessions, each saved by a human who insisted. **That is what we replace with a machine.**
⚠️ **WRITTEN FROM THE INTENT, NEVER COPIED FROM THE ENGINE** — a twin only proves that a copy agrees with itself (session lost on 2026-07-31: 3 homemade probes, 3 false verdicts). Modifying the engine **never authorizes** "adjusting" the spec to silence a red: a divergence says the two disagree, you must **DECIDE which one is right and write it down**.
📐 **EXHAUSTIVE = A PROOF, NOT A SAMPLE**: finite and small domain (3 atoms) ⇒ **408,996 cases** (3,246 rules × 126 action forms — BOUNDARY forms between two values included, 53bis) checked in ~1 s, zero dependency. AWS (Cedar/Zelkova) goes through Lean and SMT solvers because their domain is INFINITE; on a domain you can exhaust, the `for` loop is strictly stronger. Assumption accepted: *small scope* (a semantic defect shows up on small cases).
More of this doc arrives when a gesture names its subject: `language-spec-part2.md` to `language-spec-part6.md`.
