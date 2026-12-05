---
rules: [{"pattern":"skill.js","scope":[["ctxroute"],["'+suffix","includes"]],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"sources-skill.test.js","scope":[["ctxroute"],["'+suffix","includes"]],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"skill-registry-gate","scope":[["ctxroute"],["'+suffix","includes"]],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}}]
mode: "smart"
threshold: 53
---
# sources/skill.js — the "skill" SOURCE: triggers a skill by PERIMETER (0 duplicat… (5/5)
⚠️ New field/dimension → ctxroute-config.schema.json FIRST (config-gate) + mirror mutate/include/mutation.yml/dep-cruiser (mutation-workflow-gate) + re-mutation 100%.
⚠️ The `if (server == null)` guard is NECESSARY since the tool grain (2026-07-18): the concatenation `server+'/'+suffix` would be 'null/null' → a pathological entry would match any non-MCP tool. Tested (no longer an equivalent mutant). `includes(null)` remains the rejection of a missing subCand.
