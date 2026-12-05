---
rules: [{"pattern":"budget.js","scope":["ctxroute"]},{"pattern":"budget.test.js","scope":["ctxroute"]},{"pattern":"budget.property.test.js","scope":["ctxroute"]}]
mode: smart
threshold: 75
---
# budget.js — DELIVER EVERYTHING, never judge size (NO undeliverability left) (1/7)
⚠️ **THREE PATHS.** It fits in the frame ⇒ emit as-is (zero envelope, zero loop). It overflows ⇒ **split into chunks** spread over N frames. It overflows AGAIN ⇒ **QUEUE** (`emission-core.js`, prefix `remainder-`) for the next action. ⚠️ The queue and the splitting no longer live in `pretool-core.js` (moved 2026-08-05, ⑯): this PURE module is called by the EMISSION LAYER, which every emitter goes through — `orderSegments`/`baseId` (RFC 6455 order + per-document dedup) are here, the I/O is over there. Undeliverability is therefore impossible **without reservation** since 2026-08-05: any size gets through, over several actions if needed. `--frames N` is no longer a ceiling, only a **THROUGHPUT**. NEVER reintroduce a size ceiling nor a "too big" — that would make a doc's author carry a TRANSPORT defect.
⚠️ **PROTOCOL = RFC 2046 `message/partial` + RFC 6455** (not a homemade invention): each chunk carries the 3 mandatory fields — **id** (the shared marker `###END:xxxx###`), **number starting at 1**, **total** — and each frame carries `FRAME k/N`. Cut on **line boundaries**, strict order, never interleaved. Removing a single one removes a reassembly guarantee. Detail, sources and measurements → `budget-frames-reference.md`.
More of this doc arrives when a gesture names its subject: `budget-part2.md` to `budget-part7.md`.
