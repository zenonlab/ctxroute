---
mode: "smart"
rank: 512
rules: [{"pattern":"vitest-projects.mjs","scope":[["ctxroute"],["include","projects","--project=unit","experimental.fsmodulecache","experimental","--shard"]],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"vitest-projects-gate.test.js","scope":[["ctxroute"],["include","projects","--project=unit","experimental.fsmodulecache","experimental","--shard"]],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"vitest.config.mjs","scope":[["ctxroute"],["include","projects","--project=unit","experimental.fsmodulecache","experimental","--shard"]],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}}]
---
# vitest `projects` — TWO LANES, and the friction can no longer come back (2026-08… (3/3)
🛑 **NO `include` AT THE ROOT when `projects` exists**: the root creates an IMPLICIT project that reruns EVERYTHING — `--project=unit` still launched the 68 files (3 min 34 instead of 6 s), and the filter looked like it "did not work". A setting that silently CANCELS a filter is worse than a missing setting. Sealed by a part of the gate.
🛑 **`experimental.fsModuleCache` = REFUSED** (suggested by the same doc): it persists the module graph **on disk**, it is `experimental`, and **its growth is neither documented nor bounded**. Doctrine: anything that writes declares a cap + eviction in the SAME action. Without a growth measurement, no — all the more so since Windows Search is disabled on this machine precisely for SSD wear.
⚠️ `--shard` = spreading over SEVERAL machines: moot on a single workstation, useful one day in CI.
