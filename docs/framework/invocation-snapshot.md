---
rules: [{"pattern":"invocation-snapshot-pure","scope":["ctxroute"]}]
mode: smart
threshold: 25
---
# invocation-snapshot-pure.js — the arrival order survives the daemon's death (1/3)
🔴 **BORN OF A RE-INJECTION MEASURED IN PRODUCTION 2026-09-19, ON THE OPERATOR'S OWN CONVERSATIONS.** This daemon exits BY DESIGN at every code delivery (`process.exit(90)`), and the accepted criterion is that a restart is invisible to the agent. **It was not, for an invocation IN FLIGHT** — and the reason is that TWO states were conflated: `doc-seen-` says WHICH documents were delivered and lives on disk, so it survives; the three invocation tables say WHICH CHUNK the k-th arriving frame serves and live in RAM, so they die. A restart therefore keeps every document marked delivered AND resets the arrival counter, so the frames landing afterwards are counted as the FIRST and re-serve chunk 1. **The document is not re-decided; the CHUNK is re-served**, and the agent sees its skill arrive a second time mid-session.
🛑 **THE FAULT THAT HID IT IS THE ONE TO REMEMBER**: an agent photographed `doc-seen-` before and after a restart, found it intact, and declared "zero document re-delivered". TRUE, and beside the question. **Proving the durable half and concluding on the whole state** is this repository's oldest error shape — committed here by the agent that had repaired those very tables the same morning.
🛑 **THE COST IS PAID AT DEATH, NEVER IN SERVICE, and that is why this is NOT a development-mode feature.** Writing these tables per frame would be 32 disk writes per action against a declared SSD-wear budget, and it was refused for that; one write while the process is exiting costs a SERVING daemon exactly nothing. A guard against a PRODUCTION defect that only runs in development protects the machine where the defect does not matter.
More of this doc arrives when a gesture names its subject: `invocation-snapshot-part2.md` to `invocation-snapshot-part3.md`.
