---
match: http-server.js
scope: ["listen", "backlog", "ECONNREFUSED", "8787"]
mode: smart
threshold: 111
---
# The Windows accept-queue ceiling — MEASURED 2026-09-17, do NOT re-derive any of this (1/23)
🛑 **EVERY NUMBER BELOW IS A MEASUREMENT ON THIS FLEET'S OWN MACHINE, never a blog post and never a
reasoning.** The method is the only door Microsoft leaves open: *"There is no standard provision to
obtain the actual backlog value"* (`winsock2/listen`, page revised 2024-02-22) — so the depth is
measured by BEHAVIOUR: a server that listens and then BLOCKS its loop, hammered with a burst, and
the count that gets queued before the first refusal IS the depth.
More of this doc arrives when a gesture names its subject: `accept-queue-ceiling-part2.md` to `accept-queue-ceiling-part23.md`.
