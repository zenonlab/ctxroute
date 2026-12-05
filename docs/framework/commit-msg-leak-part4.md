---
rules: [{"pattern":"commit-msg-leak.js","scope":[["ctxroute"],["commit-msg-check.js","forbiddenpatterns","lv.unavailable","lv.violations.length","zenon-lab-personal-data-guard.d.ts","verdict","nocoverage"]],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"commit-msg-leak.test.js","scope":[["ctxroute"],["commit-msg-check.js","forbiddenpatterns","lv.unavailable","lv.violations.length","zenon-lab-personal-data-guard.d.ts","verdict","nocoverage"]],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}}]
mode: "smart"
threshold: 25
---
# commit-msg-leak.js — the published MESSAGE is scanned too (2026-08-27) (4/5)
indistinguishable from a working gate. `tools/commit-msg-check.js` mirrors the same try/catch around
its own `forbiddenPatterns` call and checks `lv.unavailable` alongside `lv.violations.length`.
⚠️ **`types/zenon-lab-personal-data-guard.d.ts`** is the ambient module declaration that makes
`tsc` pass on a clean clone: real package present ⇒ its own types win; absent ⇒ TypeScript falls
back to this file. Kept in sync with the SLICE this repo actually calls, never the package's full API.
🔴 **`verdict(message, motifs, guard)` — THE THIRD ARGUMENT IS A SEAM, NEVER A SECOND MATCHER
(2026-10-02).** The cells that use the real package SKIP wherever it is absent, i.e. on every clean
clone and CI runner, so the CI's mutation report read 14 `NoCoverage` mutants on this module for a
