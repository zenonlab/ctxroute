---
mode: "smart"
threshold: 30
rules: [{"pattern":"freshness-scope-pure.js","scope":["stale-code.md"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"freshness-scope.test.js","scope":["stale-code.md"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}}]
---
# freshness-scope-pure.js — the code is verified ONCE PER ACTION, never per frame (2/3)
connections **30 → 2 out of 384**, then **ZERO on production**. The chain profile → callers → fix →
error rate is COMPLETE, not correlational.
🛑 **THE GUARANTEE IS NOT WEAKENED WHERE IT COUNTS.** Code changes BETWEEN actions — a delivery is a
human gesture, never something landing halfway through one tool call — and every such change is still
caught on the FIRST frame of the next action. ⚠️ The residual window (a change between frame 1 and
frame N of the SAME action) is DECLARED here rather than hidden: it is bounded by one tool call.
🛑 **THIS IS NOT THE CACHE `stale-code.md` FORBIDS BY NAME.** That ban is on caching the DISK side,
which rebuilds the baseline-by-re-read defect and hands back a green that lies. Nothing here
