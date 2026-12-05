---
mode: "smart"
threshold: 30
rank: 370
rules: [{"pattern":"stryker.conf.json","scope":[["ctxroute"],["vitest.stryker.config.mjs",".jscpd.json"]],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":".dependency-cruiser.json","scope":[["ctxroute"],["vitest.stryker.config.mjs",".jscpd.json"]],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":".jscpd.json","scope":[["ctxroute"],["vitest.stryker.config.mjs",".jscpd.json"]],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}}]
---
# stryker.conf.json / .dependency-cruiser.json / .jscpd.json — invariants (3/3)
`vitest.stryker.config.mjs` carries `testTimeout: 30000` (2026-08-16): the exhaustive differential under instrumentation + 3 runners crossed vitest's 5 s wall ⇒ aborted dry-run, INTERMITTENT. A bound lengthens no test — NEVER remove it "because it passes cold".
`.jscpd.json`: threshold 1%. Duplication detected ⇒ extract a shared module, NEVER raise the threshold.
