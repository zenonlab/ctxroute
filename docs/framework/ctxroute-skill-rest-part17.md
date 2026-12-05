---
mode: "smart"
threshold: 30
rules: [{"pattern":"ctxroute","exclude":["explain.js","ctxroute/docs/","ctxroute-config.json","NOSKILL"],"scope":["frames","http","partial","###end:xxxx###"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"],"match":["-command","-commandPaths"]}}]
---
# ctxroute-skill-rest (17/29)
## MULTI-FRAME TRANSPORT — the framework DELIVERS EVERYTHING
**Two paths, and a third that closes everything**: ① it fits in the frame ⇒ emit as-is (zero cost) ② it doesn't ⇒ split into chunks over N frames ③ it STILL overflows ⇒ QUEUE, re-emitted at the next action — no longer a delivery ceiling, only a THROUGHPUT setting. **On ALL paths, undeliverability is now impossible** — a doc of any size arrives. Never reintroduce a size cap or "split your doc": that would make the doc's AUTHOR carry a transport defect.
`frames` = the bandwidth of one action (32 today, tunable) — raising it buys CAPACITY, never speed (the gain comes from the transport: the `http` lane measured 5,300ms → 182ms per action at the same frame count). A capacity alarm names the setting the moment a doc is deferred (once per action, last frame only). The plan is MEMOIZED per invocation so N parallel frame-processes never double-consume a `once` doc — determinism replaces coordination. Three joint guardrails keep the emission queue from looping forever: the announcement counts documents (5 max, deduped); a progress guarantee forces ONE chunk out even under pressure (delivering beats describing); the chunk header itself yields before the content does.
Protocol grounded in RFC 2046 (`message/partial`) and RFC 6455 (WebSocket): a chunk id carries `#j/m`, a common `###END:xxxx###` marker anchors reassembly, order is never interleaved. `[source: <path>]` is a CONTRACT, not decoration — an agent reads that exact path to update the doc when it's wrong, which is what makes the corpus self-repairing.
