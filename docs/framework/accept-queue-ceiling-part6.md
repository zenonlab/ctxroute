---
mode: "smart"
threshold: 111
rules: [{"pattern":"http-server.js","scope":[["listen","backlog","ECONNREFUSED","8787"],["acceptex","uv_simultaneous_server_accepts","tcp.c","setsimultaneousaccepts","listen"]],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}}]
---
# The Windows accept-queue ceiling — MEASURED 2026-09-17, do NOT re-derive any of … (6/23)
| 65535 | 232 | **200** |
⇒ **Windows caps the backlog at exactly 200** (the floor of its own documented `(200, 65535)` range)
and **libuv adds 32 on top** — its pre-posted `AcceptEx` requests, `uv_simultaneous_server_accepts`,
default 32, verified in `src/win/tcp.c`. .NET has no libuv, so it shows the raw value with no `+32`.
🔴 **THIS DECOMPOSITION WAS PROPOSED, THEN WRONGLY RETRACTED, THEN PROVEN — and the retraction is the
lesson.** It was thrown out because toggling `setSimultaneousAccepts` moved nothing; that test was
INVALID — libuv posts the accept requests AT `listen()` time and the toggle was applied AFTER. **A
true hypothesis was killed with a broken instrument**, which is worse than not testing it: it removed
