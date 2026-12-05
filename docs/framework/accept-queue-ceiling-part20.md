---
match: "http-server.js"
scope: ["listen","backlog","ECONNREFUSED","8787"]
mode: "smart"
threshold: 111
---
# The Windows accept-queue ceiling — MEASURED 2026-09-17, do NOT re-derive any of … (20/23)
32.
✅ **WHAT THE MEASUREMENT COST, and it is the argument for building instruments instead of theories**:
one evening of benches produced a coherent, arithmetically exact, entirely WRONG story — ceiling 232,
7 sessions × 32 = 224, "the operator works on the cliff edge". One field at the source ended it in a
single line. **Three nights of reasoning, refuted by one number nobody had ever read.**
⚠️ **WHAT SURVIVES INTACT** is everything the benches measured about the PLATFORM — `min(backlog,200)
+ 32`, `SOMAXCONN_HINT` unreachable from Node, the per-socket linearity. Those are true facts about
Windows and they stay useful the day a real queue problem appears. They were simply never THIS
