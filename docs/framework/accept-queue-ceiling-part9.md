---
match: "http-server.js"
scope: ["listen","backlog","ECONNREFUSED","8787"]
mode: "smart"
threshold: 111
---
# The Windows accept-queue ceiling — MEASURED 2026-09-17, do NOT re-derive any of … (9/23)
separates them. **Never accept a row carrying unresolved attempts.**
## 🔑 THE CEILING IS PER SOCKET, AND THAT IS THE WAY OUT
| listening sockets in ONE process | depth per socket | total |
|---|---|---|
| 1 | 232 | **232** |
| 2 | 232, 232 | **464** |
| 4 | 232, 232, 232, 232 | **928** |
**Strictly linear.** Windows caps ONE counter; it does not cap how many counters a process owns.
