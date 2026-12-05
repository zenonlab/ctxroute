---
match: [foreign-identifier-gate.test.js, foreign-identifier-pure.test.js, foreign-identifier-pure.js, foreign-identifier-budget.json, declared-identifier.yml, cspell.json]
mode: smart
threshold: 30
---
# foreign-identifier-gate — the IDENTIFIERS of the code are English, and English is the ONLY reference (1/2)
🔴 **BORN 2026-08-24, OF A HOLE THE PROSE GATE COULD NOT SEE.** Decision ㉒ says the WHOLE project is English. `english-only-gate.test.js` held the PROSE half — scope `docs/framework/` only. The IDENTIFIERS were guarded by NOTHING, and French ones SHIPPED in the published repository. **MEASURED before this gate existed: 888 foreign occurrences over 508 distinct identifiers in 138 files**, out of 17,610 declared identifiers across 217 tracked files.
🛑 **THERE IS NO LIST OF FORBIDDEN WORDS, AND THAT IS THE DESIGN.** A list of FORBIDDEN things is stale the day it is written: it catches only what somebody thought to put in it. `cspell` INVERTS THE BURDEN OF PROOF — nothing is forbidden, what is KNOWN is declared (ordinary English + the house terms of `cspell.json`), so a German `dateipfad` and a French `verrou` are RED for the SAME reason. Fail-closed, and it covers the language nobody anticipated.
🛑 **THE WHOLE GUARANTEE RESTS ON ENGLISH BEING THE ONLY NATURAL-LANGUAGE REFERENCE.** One extra language dictionary opens that entire language while every count keeps passing — a green that lies. Hence `dictionaryFaults`: the config is made to SPEAK (`cspell dictionaries`), confronted with the manifest by EQUALITY, and any dictionary NAMED like a non-English locale is refused by SHAPE (a list of forbidden locales would repeat the very defect). 🛑 Never add a second locale to `language`.
🛑 **A FOREIGN IDENTIFIER IS RENAMED — NEVER ADDED TO `words`.** That is the one way this machinery can be disarmed while looking configured, and it is invisible once done. `words` = product, tool and API names only.
More of this doc arrives when a gesture names its subject: `foreign-identifier-gate-part2.md`.
