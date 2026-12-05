---
match: ["category-store-pure.js", "category-pure.js"]
mode: smart
threshold: 30
---
# `category` — WHO is acting: a FILTER, never a trigger (22/09/2026, identity 07/10/2026) (1/5)
⚠️ `category` NARROWS an injection another trigger already selected (`match`/`tool`/`rules`, an MCP doc's path, or the session folder) — it belongs to the `enforce`/`filterMode` family, NEVER to `match`'s. Absent on a doc/skill/tool-entry = universal, unchanged behaviour (parity — this is what every pre-existing doc still does).
🔑 **TWO DIMENSIONS, NEVER MIXED (operator, 2026-10-07)**: `match`/`scope`/`exclude` say WHAT the gesture contains and never see who performs it (observable-reach keeps `agent_id` blind to them, with its reason); `category` says WHO is acting. The identity therefore reaches the language through `category` ONLY — a new word for it would be a synonym.
⚠️ **THE MEANING LIVES IN ONE PURE MODULE, `src/category-pure.js`**, read by the validator (`frontmatter` registry), the gate (`categoryExcluded`) and both shells. Never restate it elsewhere.
⚠️ **FORMS** (same as `scope`): flat `["a","b"]` = ONE group, a OR b (the 22/09 meaning, untouched) · grouped `[["a"],["b"]]` = AND of groups · mixed = REFUSED. `parse()` reads `[[` as JSON for `category` like for `scope` (the note-55 trap: cut on its commas a grouped value becomes flat literals, refused by nothing).
🛑 **A `-name` SUBTRACTS, IT NEVER JOINS THE OR.** A group holds ⇔ (no positive, or one positive carried) AND every negative is MEASURED and NOT carried. `["role:subagent", "-type:Explore"]` = sub-agents except Explore. Read as an OR it meant "sub-agent OR not Explore" and let the MAIN agent in — caught by a senior review before a line was written. Same shape as `exclude` (∀¬).
More of this doc arrives when a gesture names its subject: `category-part2.md` to `category-part5.md`.
