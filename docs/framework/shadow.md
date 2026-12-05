---
rules: [{"pattern":"loader.js","scope":["ctxroute"]},{"pattern":"loader.test.js","scope":["ctxroute"]},{"pattern":"oracle.js","scope":["ctxroute"]},{"pattern":"shadow-relic-extinct.test.js","scope":["ctxroute"]}]
mode: smart
threshold: 30
---
# loader.js / oracle.js — the switch-over survivors (the shadow itself is DELETED) (1/2)
⚠️ `loader.js` = PURE (frontmatter corpus → ordered rules): sort PER RULE (`rank` per entry for the 23 INTERLEAVED docs), docs without rank AFTER the ranked ones (alpha). Stryker-mutated 100%.
🔴 **`rulesOfDecl` IS THE ONLY ROAD FROM A WRITTEN FRONTMATTER TO A DECISION — AN OPERATOR MISSING THERE IS INERT IN THE WHOLE CORPUS.** Measured 19/08/2026: `keys` shipped with a schema, a validator, a dedicated suite, 959 green tests and 100 % mutation, and was DROPPED in BOTH branches (`match` and per-entry `rules`) ⇒ alive on every hand-built rule, i.e. in every test, and **dead in every real doc**. 🛑 **An operator proven on a literal rule object is not proven at all** — that is why `operator-consumption-gate.test.js` goes THROUGH this function (cells `corpus/frontmatter-*`), never through a rule written by hand.
⚠️ **`keys` is propagated WITHOUT a shape check**, unlike its neighbours: `keyDecision` is TOTAL (absent, string or null all mean "no narrowing"), so a guard would decide nothing and Stryker's "always assign" mutant would survive forever. The rule therefore ALWAYS carries the field, even `undefined` — and `loader.test.js` says so out loud in its expectations. Equivalent mutant eliminated by CONSTRUCTION, never tested.
⚠️ `oracle.js` = the ONLY reader of protect-files output. ONE consumer left (`file-differential.test.js`) since the shadow went: that is NOT a reason to inline it back — the rule is "one parser", violated the moment a SECOND caller improvises one (experienced 3× on 15/07/2026).
More of this doc arrives when a gesture names its subject: `shadow-part2.md`.
