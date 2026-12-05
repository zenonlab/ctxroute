---
match: [http-daemon-lifecycle.test.js]
mode: smart
threshold: 35
---
# http-daemon-lifecycle.test.js — the daemon lives for weeks, or it does not ship (1/4)
🛑 **A DAEMON HOLDS ITS CODE IN MEMORY — the defect a spawned hook CANNOT have.** After a `git pull` it looks perfectly healthy and serves yesterday's logic: a GREEN THAT LIES. 🔴 The guard was an INFERENCE until 2026-08-24 (*"the kernel tells us a file changed"*): on the FROZEN copy, which nothing had written to, the daemon still killed itself **258 times**, and the killing event carried `mtime` and `ctime` UNCHANGED with **only `atime` moving**. Merely READING a file killed the service. ✅ Freshness is now an OBSERVATION at the point of use — bytes COMPILED against bytes on disk. Full account: `stale-code.md`.
🛑 **WE WATCH DIRECTORIES, NEVER FILES, AND CELL ② PROVES IT ON THE REAL KERNEL.** Git renames over its target, so a file watch follows the dead inode and goes SILENTLY deaf — worse than no watch. The watched set is DERIVED from `require.cache`, `node_modules` excluded. ⚠️ The watch is an OPTIMISATION since 2026-08-24, no longer the guarantee.
🛑 **`corpus.enableCache` USES THE SAME WATCH AND MUST NOT BE HARMONISED WITH IT** — a spurious invalidation there costs one re-read, where a spurious exit cost the fleet its injection window. They answer opposite questions on purpose.
More of this doc arrives when a gesture names its subject: `http-daemon-lifecycle-part2.md` to `http-daemon-lifecycle-part4.md`.
