---
rules: [{"pattern":"matcher-suite-check.js","scope":[["ctxroute"],["exports"]],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"matcher-suite-check.test.js","scope":[["ctxroute"],["exports"]],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}}]
mode: "smart"
threshold: 20
---
# matcher-suite-check.js — the linked package's suite runs, or nothing guards the … (2/2)
⚠️ The package is resolved through its declared `exports`, then walked up to its `package.json` — a
plain `/package.json` subpath is BLOCKED by that package's own exports map. Do not "simplify" it
back to a path join: the sibling is a real dependency, addressed as one.
