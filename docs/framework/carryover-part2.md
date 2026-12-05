---
match: ["carryover-pure.js","carryover-pure.test.js","http-carryover.test.js"]
mode: "smart"
threshold: 30
---
# carryover-pure.js — a frame that never connects no longer COSTS the content (2/4)
content" and "a connection was lost" now end in the SAME place, the queue.
🛑 **A HARVESTED INVOCATION SERVES NOTHING MORE, AND THAT HALF IS NOT OPTIONAL** — without it a late
frame would deliver text the harvester has just taken over. Ownership MOVES, it is never shared, and
the transfer is atomic because the daemon is single-threaded: no lock, no timer, no liveness probe.
🛑 **NOTHING HERE ASKS WHETHER AN INVOCATION IS FINISHED — that is NOT an available fact** (no harness
emits a closing event; one agent runs several tool calls at once, 31 false alarms out of 32 paid for
assuming otherwise). Only two facts are used: a frame arrived, and a new invocation is deciding.
⚠️ **HARVESTING A STILL-LIVE INVOCATION IS HARMLESS BY DESIGN**: its content rides on the harvester's
