---
rules: [{"pattern":"lint-corpus","exclude":["node_modules"],"scope":["project-anchored-pattern","nekora-effacer","projectroots","lint-corpus.js"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"lint.js","scope":[["ctxroute"],["project-anchored-pattern","nekora-effacer","projectroots","lint-corpus.js"]],"exclude":["node_modules"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"lint.test.js","scope":[["ctxroute"],["project-anchored-pattern","nekora-effacer","projectroots","lint-corpus.js"]],"exclude":["node_modules"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}}]
mode: "smart"
threshold: 30
rank: 556
---
# lint.js / lint-corpus.js — FLEET audit (the framework audits itself) (3/3)
⚠️ **`project-anchored-pattern` = ERROR (2026-11-01)**: a pattern that crosses a PROJECT's own folder (`nekora/src/`) is silent in any copy of that project — a git worktree has another folder name. Measured: a sub-agent in `nekora-effacer/` received 0 file doc, then was blamed for working blind. Remedy (the lint says it): the in-project part as the pattern, the project in `scope`. 🛑 IF you change how project roots are derived (`projectRoots` in `lint-corpus.js`: the skills' BARE match terms), you MUST keep them derived — a copied list only knows the past. 1 offender out of ~1,200 docs when written, 0 exemption.
