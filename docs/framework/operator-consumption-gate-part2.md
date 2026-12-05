---
mode: "smart"
threshold: 30
rules: [{"pattern":"operator-consumption-gate.test.js","scope":["skillrules"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}}]
---
# operator-consumption-gate.test.js — "declared" must mean "consumed", ON EVERY DI… (2/2)
⚠️ **ANTI-VACUITY IS THE LOAD-BEARING PART**: every base case must ACTUALLY inject. Without it a broken probe (wrong tool name, atom nowhere) turns the whole table green while proving nothing — the failure mode of every negative test.
⚠️ `keys` needs a filter to bite on (it narrows the UNIVERSE the others read, it is not a filter itself) ⇒ its base carries a `scope`. Giving it an empty base would pass forever.
⚠️ Part ② states the MCP corpus REFUSES every narrowing operator — the honest check is not "it ignores them" but "it says so, loudly": that is what makes "accepted and inert" impossible there by construction.
🛑 NEVER silence a red by widening the table: a red says a DIMENSION dropped an operator. Seen turning red on the real defect (sabotage of `skillRules`, cell `skill/match` named).
