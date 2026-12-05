---
rules: [{"pattern":"commit-msg-leak.js","scope":[["ctxroute"],["commit-msg-check.js","leak-list.privateterms"]],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"commit-msg-leak.test.js","scope":[["ctxroute"],["commit-msg-check.js","leak-list.privateterms"]],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}}]
mode: "smart"
threshold: 25
---
# commit-msg-leak.js — the published MESSAGE is scanned too (2026-08-27) (2/5)
cell for a leak in the body (without it the exclusion could swallow the whole message and stay
green).
⚠️ **PURE**: the module decides, the shell (`tools/commit-msg-check.js`) reads the file and builds
the patterns. Stryker does not mutate test code — a rule written in a suite is verified by nothing.
⚠️ It consumes the SAME terms as the file gate, through `leak-list.privateTerms()`. A second term
source would be a second truth, and the two would drift apart the day one is edited.
🔴 **TRI-STATE, 2026-08-30 — the matcher package is a `file:../personal-data-guard` sibling
checkout, present on the maintainer's machine and ABSENT on any clean clone or CI runner.** A
