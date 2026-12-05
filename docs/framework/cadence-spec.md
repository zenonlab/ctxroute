---
match: [cadence-spec.js, cadence-differential.test.js]
mode: smart
threshold: 35
---
# cadence-spec.js + cadence-differential.test.js — THE OTHER HALF, NOW JUDGED (19/08/2026) (1/3)
🔴 **WHY: HALF THE LANGUAGE HAD A MACHINE JUDGE AND HALF DID NOT.** `language-spec` says WHICH docs a gesture selects; this one says whether a selected doc is DELIVERED and whether the gesture is REFUSED. Until today the cadence had only tests that CALL `gate.js` — so they proved what it DOES, never what it SHOULD DO. **And that axis had already paid it twice, both "accepted and inert":** `enforce` not transported to the MCP channel (the word that REFUSES, mute exactly where the founding incident lives — the Stripe click), then `defaults.mcp` short-circuited by a source that FILLED a default. Both found by ARMING them for real, never by a test.
📐 **11,346 EXHAUSTIVE cases** (cascade 1,890 · delivery/drift 384 · memory/alternation/filter 9,072) — a proof, not a sample. **FOUND ON ITS FIRST RUN: 43 divergence classes, one single defect** — `threshold` had a DIFFERENT validity rule per stage (② demanded `>= 1`, ① and ③ took any integer) ⇒ `0` got through, and `smart` with threshold 0 evaluates `drift >= 0` = always true = **a second way to say `dumb`, silently, for the whole fleet**.
🛑 **"THE UPSTREAM VALIDATORS REFUSE 0" IS NOT A DEFENCE**: `config-gate` is a TEST, not a runtime guard — nothing validates `ctxroute-config.json` when the hook reads it. Defense in depth: the engine never trusts its input.
More of this doc arrives when a gesture names its subject: `cadence-spec-part2.md` to `cadence-spec-part3.md`.
