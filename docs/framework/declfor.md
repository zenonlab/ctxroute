---
match: declfor-gate.test.js
mode: smart
threshold: 30
---
# declfor-gate.test.js — a FILTERED decision key is a DEAD key (2026-08-06) (1/3)
🔴 **REAL DEFECT, THE COSTLIEST POSSIBLE**: `enforce` (the word that REFUSES an action, shipped 08-05) was not copied over by `sources/mcp.js#declFor` ⇒ accepted by `validateMcp`, documented everywhere, **INERT on the MCP channel** — that is, precisely where the FOUNDING incident lives (the Stripe payment click). Found 24 h later by arming it FOR REAL: `create_refund` returned `allow`. **A safety catch that does not catch is WORSE than nothing: we trust it.**
🛑 **THE CAUSE WAS A COMMENT**: "a decl carries ONLY cadence" — right in substance (a source arbitrates nothing), read as "so don't copy `enforce`". **Transporting ≠ deciding**: a decl TRANSPORTS what the author declared, `gate.js` alone decides.
⚠️ **WHY THE VOCABULARY SYMMETRY GATE DID NOT SEE IT**: it checks that a key is ALLOWED in the 4 corpora (validation), not that it is TRANSPORTED to `gate.decide` (propagation). Two distinct invariants — admitting and honoring are not the same thing.
⚠️ **KEYS DERIVED FROM `gate.js`** (the `xForDoc` resolvers), never copied: a list here would diverge, which is the very bug we hunt. `bloque` is excluded — it is the VERDICT, not a frontmatter key.
⚠️ **PART ③ = ANTI-BLIND-SPOT, do not remove it**: without it, a key added without a sample would give `undefined === undefined` ⇒ GREEN while it is filtered. The gate would certify itself.
⚠️ EXPLICIT `false` must survive (part ④): it is the only way to UNSUBSCRIBE from a `defaults.{source}.enforce`. An "empty value" filter would make unsubscription impossible.
More of this doc arrives when a gesture names its subject: `declfor-part2.md` to `declfor-part3.md`.
