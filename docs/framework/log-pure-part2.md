---
rules: [{"pattern":"/log-pure.js","scope":[["ctxroute"],["rotationplan","typeof","resolvelogging","logging"]],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"/log-pure.test.js","scope":[["ctxroute"],["rotationplan","typeof","resolvelogging","logging"]],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}}]
mode: "smart"
threshold: 40
---
# log-pure.js — how every journal behaves: setting, level, format, rotation (2026-… (2/2)
🔑 **`rotationPlan(keptFiles)`: remove `.k`…`.9` (stranded by a LOWERED setting), shift oldest first, then current → `.1`; k = 1 removes the current file.** A rename OVERWRITES its target: that is the eviction. An unusable count falls back to the DEFAULT (2), never to "keep everything" — no plan ever touches a suffix past `.9`.
⚠️ **No `typeof` guard in `resolveLogging`, deliberately**: a primitive has no `logging` property, so a guard there was an EQUIVALENT mutant (measured) — removed at source, never frozen by a test.
