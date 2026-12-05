---
match: [thread-channel-pure.js, owner-ops.js, owner-client.js, state-owner-thread.js, state-owner-entry.js, thread-boot.js, state-owner-thread.test.js]
mode: smart
threshold: 30
---
# state-owner — ONE memory, asked from another thread, synchronously (1/5)
🔴 **WHY IT EXISTS, MEASURED 2026-09-19: a `Map` handed to a worker is COPIED, NEVER SHARED.** Each
thread is its own V8 isolate; only a `SharedArrayBuffer` crosses. The frame sequencer's whole
premise — in its own header — is *"the daemon is a SINGLE PROCESS that sees every connecting request
of one invocation"*, and N threads each holding their own tables make that premise FALSE while
looking exactly as if it held. The cost was measured the day before on the socket side: one document
of 17 chunks over 32 frames, at 4 sockets, had chunks 1..8 delivered FOUR TIMES and chunks 9..17
delivered NEVER. **The duplication was visible; the loss was not.**
🛑 **THE ASKING IS SYNCHRONOUS AND THAT IS A REQUIREMENT, not a style.** `pretool-core` calls
More of this doc arrives when a gesture names its subject: `state-owner-part2.md` to `state-owner-part5.md`.
