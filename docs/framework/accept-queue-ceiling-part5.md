---
match: "http-server.js"
scope: ["listen","backlog","ECONNREFUSED","8787"]
mode: "smart"
threshold: 111
---
# The Windows accept-queue ceiling — MEASURED 2026-09-17, do NOT re-derive any of … (5/23)
## 🔑 THE MECHANISM, PROVEN BY TWO INDEPENDENT RUNTIMES — `depth = min(backlog, 200) + 32`
Low values separate "the ceiling is capped" from "the argument is inert", and the argument WORKS:
| declared | Node depth | .NET depth |
|---|---|---|
| 1 | 33 | — |
| 64 | 96 | **64** |
| 200 | 232 | **200** |
| 511 | 232 | **200** |
