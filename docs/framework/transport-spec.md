---
match: [Transport.tla, runs.json, run-tlc.mjs, transport-spec-gate.test.js, transport-conformance.test.js, transport-spec-tlc.test.js]
mode: smart
threshold: 40
---
# specs/tla/ — TLA+ spec of the TRANSPORT FRONTIERS (2026-08-20) (1/4)
⚠️ **SCOPE IS A DECISION**: leader election among N parallel frame processes (`pretool-core.js`), the `remainder-` queue (`emission-core.js`), the lock (`lock.js`), the atomic write (`session-store.js`). The DECISION CORE (`gate.js`, `sources/*`) is DETERMINISTIC ⇒ never specified — it would model a pure function.
⚠️ **THE ORDER OF THE THREE WRITES CARRIES THE PROOF**: queue → state → plan. Publishing the plan LAST is what makes a dead leader harmless to the survivors (they recompute the same split by determinism instead of half-replaying an unfinished plan). Reordering ⇒ update `Transport.tla` AND re-run `npm run spec:tlc`. Sealed by the drift shield in `transport-spec-gate.test.js`.
✅ **THE SPEC FOUND A REAL DEFECT AND IT IS NOW CLOSED (2026-08-20).** The lock-less fallback DELIVERED a fresh `once` and RECORDED NOTHING (it may not write), so the next leader re-decided it as fresh and delivered it TWICE. Fixed by delivering `gate.injectLockless` — everything EXCEPT `once` — a cure `TransportCandidateFix.cfg` proved sufficient BEFORE it was written. 🛑 `TransportKnownDefect.cfg` is therefore a LEGACY negative-check now: it models the design we LEFT and must stay RED for ever. If it ever goes GREEN, `AtMostOnceDelivery` has stopped discriminating and the proof in `Transport.cfg` is hollow. NEVER delete it, NEVER make it green.
More of this doc arrives when a gesture names its subject: `transport-spec-part2.md` to `transport-spec-part4.md`.
