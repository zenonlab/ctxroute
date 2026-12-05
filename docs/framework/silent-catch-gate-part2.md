---
rules: [{"pattern":"silent-catch-gate.test.js","scope":[["ctxroute"],["catch","canary-check.js","service","lock.js"]],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"no-silent-catch.yml","scope":[["ctxroute"],["catch","canary-check.js","service","lock.js"]],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"silent-catch-budget.json","scope":[["ctxroute"],["catch","canary-check.js","service","lock.js"]],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}}]
mode: "smart"
threshold: 40
---
# silent-catch-gate — no `catch` of `src/` swallows an error without a written rea… (2/2)
✅ Seen RED 2026-10-04 both ways: a silent `catch` in a new `src/` file (not declared), and the reporting `catch` of `canary-check.js` made silent (count above the declaration). 📐 Measured that day: 155 swallowing catches across `src/`, `tools/` and `service/`; after the work, 77 declared silences in `src/`; the one known loss left unreported is the fail-open of `lock.js` (a require cycle, declared in the budget).
