---
mode: "smart"
threshold: 111
rules: [{"pattern":"http-server.js","scope":[["listen","backlog","ECONNREFUSED","8787"],[".net","socket.listen","65535","-65535","somaxconn_hint"]],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}}]
---
# The Windows accept-queue ceiling — MEASURED 2026-09-17, do NOT re-derive any of … (7/23)
correct knowledge and looked rigorous doing so. 🛑 Before retracting anything here, prove the
INSTRUMENT first.
## 🔴 AND THE HINT WORKS — OUTSIDE NODE. THE WALL IS OUR RUNTIME, NOT WINDOWS.
Same machine, same method, same second, `.NET` `Socket.Listen(int)` straight to Winsock:
| declared | .NET, long window | control |
|---|---|---|
| `65535` | 200 queued, **500 refused** | 200 queued, **1300 refused** (1,500 attempts) |
| `-65535` = `SOMAXCONN_HINT(65535)` | **700 queued, 0 refused** | **1500 queued, 0 refused** |
