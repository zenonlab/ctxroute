---
match: state-write-under-lock-gate.test.js
mode: smart
threshold: 31
---
# state-write-under-lock-gate — the queue invariant is no longer carried by prose (1/3)
- 🔑 **WORK ITEM 58 IS ANSWERED: the cross-process lock MUST exist.** The critical section is a **leader election + memoized plan** across N parallel frame processes (one decides and writes, the others read the plan back), never a per-doc counter — so decomposing state per doc would NOT remove it. It already uses the OS primitive (atomic `mkdir`): nothing is reimplemented.
- 🛑 **SCOPE = WRITES ONLY.** Reading never needed the lock, and putting `{}` back on the lockless path was a real production bug (orphan chunk). Do not widen this gate to reads.
- ⚠️ **DERIVED from the SHAPE of a write** (`ast-grep`, never regex), so a writer added tomorrow is covered the day it is written. The rule ALSO matches `.emit(` — that half is what makes the `emission-core.js` exemption TRUE rather than trusted — and, since 2026-08-23, `.purge(` / `.purgeByPrefix(`: **a DESTRUCTIVE write is a write**, and the PreCompact sweep was the last durable writer with no lock (TLC `StatePurgeWindow`).
- ⚠️ **An ALIAS that hides a write is FLAGGED, and that is intended** (it bit on `legacy-mcp-inject.js`): once a write sits behind an indirection, its safety can no longer be read at the call site. Justify it or unwrap it.
- 🛑 **EXEMPTION = the caller holds the lock, or a RELIC — with the reason.** The INVERSE part turns red as soon as an exemption stops being needed. Never list a LIVE unlocked writer.
More of this doc arrives when a gesture names its subject: `state-write-under-lock-part2.md` to `state-write-under-lock-part3.md`.
