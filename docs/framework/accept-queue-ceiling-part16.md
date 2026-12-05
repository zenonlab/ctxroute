---
mode: "smart"
threshold: 111
rules: [{"pattern":"http-server.js","scope":[["listen","backlog","ECONNREFUSED","8787"],["econnrefused"]],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}}]
---
# The Windows accept-queue ceiling — MEASURED 2026-09-17, do NOT re-derive any of … (16/23)
## 🔴🔴 THE HYPOTHESIS IS DEAD — MEASURED AT THE SOURCE THE DAY IT WAS BUILT (2026-09-17)
The instrument was deployed and the daemon answered within the hour, during a live burst of
`ECONNREFUSED` on the operator's screen:
```
event=serve-stall elapsedMs=9365 bodyMs=9329 freshMs=0 handleMs=35 peakConn=32 openConn=7
```
**`peakConn = 32`.** That is the high-water mark over the whole life of the process, across a working
session with parallel tool calls. The accept queue measured above is **232**. ⇒ **the queue was never
