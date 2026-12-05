---
mode: "smart"
threshold: 111
rules: [{"pattern":"http-server.js","scope":[["listen","backlog","ECONNREFUSED","8787"],["65535","listen_backlog","-65535","somaxconn_hint","false)"]],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}}]
---
# The Windows accept-queue ceiling — MEASURED 2026-09-17, do NOT re-derive any of … (2/23)
## The ceiling is 232 on this machine, and NOTHING moves it
| declared | measured depth |
|---|---|
| `511` (Node default) | **232** |
| `65535` (what `LISTEN_BACKLOG` declares) | **232** |
| `-65535` = `SOMAXCONN_HINT(65535)` | **232** |
| `setSimultaneousAccepts(true/false)` | **232** |
Stable across 12+ runs. 🔴 **`SOMAXCONN_HINT` IS THE DOCUMENTED ESCAPE HATCH AND IT DOES NOT REACH
