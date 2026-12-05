---
rules: [{"pattern":"state-crdt-pure.js","scope":["ctxroute"]},{"pattern":"state-crdt-pure.test.js","scope":["ctxroute"]},{"pattern":"state-crdt-pure.property.test.js","scope":["ctxroute"]}]
mode: smart
threshold: 47
---
# state-crdt-pure — WRITES THAT COMMUTE, so no lock has to be right (2026-08-23) (1/5)
🔑 **TWO ACTORS DOING A READ-MODIFY-WRITE ON ONE STATE HAVE THREE OUTCOMES, NOT FOUR**: (a) a lock — correct while everyone agrees on its ADDRESS and every exemption stays true · (b) operations that COMMUTE — correct unconditionally · (c) one writer — correct while it lives. This repo is in (a) and paid both conditions on 2026-08-23 (**209 lost read-modify-writes out of 800** on a `remainder-` key; control, both locked: 0-1 of 800). (c) fails too: the daemon exits BY DESIGN at every edit. This module is (b).
🛑 **NOTHING USES IT, ON PURPOSE, AND THE LOCK STAYS.** Expand/contract: proven before wiring, switch-over is a separate gesture with its own GO. It is a BELT removal for the lock's two CONDITIONS, never for the lock.
🛑 **THREE LATTICE PIECES, NO FOURTH**: G-SET (union) · G-COUNTER (one slot per WRITER, merge = per-slot MAX, value = SUM) · MAX-REGISTER (per-key max). `merge` is commutative, associative, idempotent and every write is monotone — those four facts, together, are what make an interleaving converge with no lock, no order, no clock.
🛑 **EVERY RESET OR REMOVAL BECOMES AN ADDITION TO A SECOND GROWING SET, READ AS A DIFFERENCE** — that is the whole trick, used three times: the queue's consumption → `emitted`, remaining = `decided − emitted` · the drift counter's reset → `recalled`, drift = `actions − recalled` · the refusal toggle → `denied`, refused ⇔ `denied[d] === recalled[d]`. **Removal never commutes; addition always does.** The `driftUnit: "turn"` path of `gate.js` ALREADY had this shape — the `tool` path is the same quantity written the non-commutative way.
More of this doc arrives when a gesture names its subject: `state-crdt-part2.md` to `state-crdt-part5.md`.
