---
mode: "smart"
threshold: 111
rules: [{"pattern":"http-server.js","scope":[["listen","backlog","ECONNREFUSED","8787"],["http-lane.md"]],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}}]
---
# The Windows accept-queue ceiling — MEASURED 2026-09-17, do NOT re-derive any of … (11/23)
## Why this matters here — the production numbers, with their status
📐 **MEASURED against the LIVE daemon 2026-09-17** (`Get-NetTCPConnection -RemotePort 8787
-State Established`, sampled 105 times over 25 s): **MAX 32 simultaneous connections for ONE
session**, distribution `0 × 95 · 18 × 1 · 32 × 9`.
🔴 **THIS REFUTES THE BENCH'S `maxSimultaneous = 1`** quoted in `http-lane.md`. That bench pointed a
real client at a STUB ON ANOTHER PORT — its own declared limit — so the figure never described the
production path. **A green on a twin is not a green on the thing**, again.
⚠️ **THE LINK TO THE REFUSALS IS THE LEADING EXPLANATION, NOT A PROVEN CAUSE — say it that way.**
