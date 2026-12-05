---
rules: [{"pattern":"lock.js","scope":["ctxroute"],"exclude":["package-lock.json"]},{"pattern":"lock.test.js","scope":["ctxroute"]}]
mode: smart
threshold: 33
rank: 366
---
# lock.js — invariants (1/3)
⚠️ REAL BUG ALREADY LIVED THROUGH (15/07/2026): `fs.mkdirSync(lockDir)` WITHOUT `{recursive:true}` on the PARENT folder fails with `ENOENT` (not `EEXIST`) on a fresh checkout where `state/` does not exist yet — invisible locally (folder already created by previous runs), broke in CI. The fix creates the parent chain upfront (`recursive:true`, idempotent, concurrency-safe) BEFORE the atomic acquisition attempt.
NEVER delete the `lock.test.js` "fresh checkout" test (folder `TMP_ROOT` never created before the test) — it is the only test that would have caught this bug.
`withLock` is FAIL-OPEN on timeout (`fallback`) — NEVER block the hook indefinitely over lock contention.
`CTXROUTE_LOCK_TIMEOUT_MS` = env RESERVED FOR TESTS (19/07/2026, paths.js doctrine): concurrency tests raise the timeout to prove ATOMICITY independently of load (2 s legitimately expiring under load = intended fail-open, not a bug). NEVER a user setting — prod = 2000 ms.
More of this doc arrives when a gesture names its subject: `lock-part2.md` to `lock-part3.md`.
