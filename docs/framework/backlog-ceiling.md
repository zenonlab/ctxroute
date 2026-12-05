---
match: backlog-ceiling-pure.js
mode: smart
threshold: 30
---
# backlog-ceiling-pure — SAY what the kernel allows, never REFUSE to start (1/3)
🔴 **IT REPLACES A WALL, AND THAT IS THE WHOLE POINT (2026-09-17).** An installer
precondition shipped that morning refusing to install when `net.core.somaxconn` sat
below 4096 — for a burst-refusal class measured ABSENT hours later (daemon peak
**32** against a queue measured at **232**, and no connection attempt on the wire at
all). **A guardrail with no measured disease, aimed at your own adopters, is a
denial of service.** The Redis pattern is the industry answer and it is the
opposite: observe, record, never block. PostgreSQL documents it; neither refuses to
start.
More of this doc arrives when a gesture names its subject: `backlog-ceiling-part2.md` to `backlog-ceiling-part3.md`.
