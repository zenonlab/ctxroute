---
match: [State.tla, state-runs.json, state-spec-gate.test.js, store-resolve.js, memory-store-pure.js]
mode: smart
threshold: 42
---
# specs/tla/State.tla — TLA+ spec of the DURABILITY frontier (2026-08-23) (1/4)
⚠️ **SCOPE, AND IT IS THE COMPLEMENT OF `Transport.tla`, NEVER AN OVERLAP.** `Transport.tla` proves DELIVERY (leader election, the `remainder-` queue, the split); this module proves DURABILITY: N processes doing a read-modify-write on the SAME durable key, and one question — *once a delivery has been RECORDED, can that record disappear?* The decision core is deterministic and stays out of both.
🛑 **THE ABSTRACTIONS CARRY THE PROOF, so changing any of them means updating `State.tla` and re-running `npm run spec:tlc`**: ① tmp+`rename` makes a write ONE step (nothing is ever corrupt — what is lost is an UPDATE) · ② `plan-` is the ONLY ephemeral prefix, so the durable class is everything else and BOTH lanes write it to the same files · ③ every durable writer takes the lock at `store-resolve.docLockDir`/`turnLockDir` · ④ a purge takes NO lock. Sealed by `state-spec-gate.test.js`, which reads those four facts out of the code.
🛑 **ZERO CLOCK IN THE MODULE, AND THE TWO FORCING KNOBS ARE WHY.** An INFERENCE about death is modelled as pure nondeterminism (`STALE_FORCING` — a held lock may simply be taken); a PROOF of death is modelled as a guard on the owner's liveness (`KERNEL_FORCING` — `~alive[lockOwner]`, which in the code is `process.kill(pid, 0)` answering `ESRCH`). Introducing a timer here would model a THIRD protocol and quietly make every verdict about it. ⚠️ `KERNEL_FORCING` is only FAITHFUL while the code really asks an authority that knows — anchored by `state-spec-gate.test.js`, which holds `lock.js` to that question and to exactly ONE remaining clock comparison (the unidentified-holder residual).
More of this doc arrives when a gesture names its subject: `state-spec-part2.md` to `state-spec-part4.md`.
