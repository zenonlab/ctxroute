---
mode: "smart"
threshold: 30
rules: [{"pattern":"freshness-scope-pure.js","scope":["tool_use_id"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"freshness-scope.test.js","scope":["tool_use_id"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}}]
---
# freshness-scope-pure.js — the code is verified ONCE PER ACTION, never per frame (3/3)
remembers anything ABOUT A FILE — only that a given ACTION was verified, and the record dies with the
entry. The comparison itself is untouched.
⚠️ **FAILS TOWARDS MORE WORK, NEVER TOWARDS STALE CODE**: no table, no `tool_use_id`, or an eviction
⇒ VERIFY. That is the historical behaviour byte for byte, so any caller that cannot name its action
keeps the full guarantee. 🛑 An inverted condition here silently restores the per-frame waste — which
is exactly why the decision lives in a PURE module (mutated) and not in the I/O shell where it first
shipped and where Stryker never looks.
