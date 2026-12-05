---
mode: "smart"
threshold: 30
rules: [{"pattern":"mutation-plancher-gate","scope":["harness-conformance.js","harness-profile.js","'cwd'","stryker-incremental.json"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}}]
---
# mutation-plancher-gate — Stryker's GLOBAL threshold is blind to one file collaps… (2/2)
🔴 **THE INCREMENTAL CACHE LIES WHEN A *DEPENDENCY* CHANGES — MEASURED 19/08/2026, TRUE FOR THE WHOLE FLEET.** Local: `100.00 %, 0 survivors`. CI (clean clone, hence no cache): `harness-conformance.js` at 99.25 %, **1 survivor**. Cause: that file had NOT changed — only `harness-profile.js` had — and Stryker does not invalidate the DEPENDANTS of a modified file. The survivor was a `'cwd'` literal turned redundant because the profile now declares it: an equivalent mutant CREATED by a change in ANOTHER file.
⚠️ ⇒ **A green local run WITH the cache proves nothing as soon as a shared datum is touched** (profile, constant, schema). The judge is a cacheless run (`rm reports/stryker-incremental.json`) OR the CI. 🛑 Do NOT drop `incremental: true` for that: it takes the run from ~1 h to ~1 min locally (measured that day: 2,360 mutants, ~1 h estimated without cache). Keep the cache FOR THE LOOP and trust the CI FOR THE VERDICT — exactly the "async detection, not prevention" split.
