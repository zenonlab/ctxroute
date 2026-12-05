---
rules: [{"pattern":"lifecycle-log-pure.js","scope":["ctxroute"]},{"pattern":"lifecycle-log.js","scope":["ctxroute"]},{"pattern":"lifecycle-log-pure.test.js","scope":["ctxroute"]},{"pattern":"lifecycle-log.test.js","scope":["ctxroute"]},{"pattern":"journal-boundary-gate.test.js","scope":["ctxroute"]}]
mode: smart
threshold: 119
---
# lifecycle-log — THE DAEMON SAYS WHAT HAPPENED TO IT (2026-08-22) (1/13)
🔴 **THE DEFECT: the state daemon died and restarted NINE TIMES IN ONE HOUR, exit code 90, and left NOTHING** — no instant, no reason, nothing to count. The deaths are CORRECT by design (`watchOwnCode` refuses to serve stale logic, the OS restarts us; on Linux socket activation even makes them free) and the design is not the problem. **The SILENCE was**, and an unobservable failure costs one round trip PER HYPOTHESIS — this repository has paid that in CI twice.
🛑 **SPACE DECLARES ITSELF, SO THE CEILING SHIPPED IN THE SAME GESTURE AS THE WRITER.** 🔑 **SINCE 2026-10-04 (K) THE CEILING IS THE ADOPTER'S `logging` SETTING, AND THE DISK IS TOUCHED ONLY BY `log.js`** — this file is a thin door that keeps the daemon's closed vocabulary. The bound stays STRUCTURAL: rotation by size before a write, every rename OVERWRITES its target, generations past `keptFiles` are REMOVED (`log-pure.rotationPlan`), and both knobs have hard bounds. Default = the old journal to the byte (256 KB × 2 files); worst case 8 MB × 10 per journal, declared in `disk-writers.json`. 🛑 IF you need another journal, add it to `log-journals-pure.journals()` — never a second file written from here.
More of this doc arrives when a gesture names its subject: `lifecycle-log-part2.md` to `lifecycle-log-part13.md`.
