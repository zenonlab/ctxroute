---
rules: [{"pattern":"invocation-snapshot-pure","scope":[["ctxroute"],["json.parse"]],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}}]
mode: "smart"
threshold: 25
---
# invocation-snapshot-pure.js — the arrival order survives the daemon's death (3/3)
⚠️ **TRUNCATION KEEPS THE TAIL**: the tables are LRU-ordered by insertion, so the newest entries are the invocations still in flight — precisely what a restart must not lose. Keeping the head would faithfully preserve what no longer matters.
⚠️ **NO tmp+rename, DELIBERATELY**: a truncated file fails `JSON.parse`, the decode is fail-open, and the next clean exit rewrites it whole. Atomicity protects a TRUTH; this is a cache of arrival counters whose worst loss is what we already accept.
