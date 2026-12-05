---
match: ["worker-pool-pure.js","worker-pool-pure.test.js","thread-listener.test.js","server-thread.js","thread-pool-differential.test.js"]
mode: "smart"
threshold: 30
---
# multi-core — ONE THREAD, ITS OWN SOCKETS. And sockets are not threads. (8/13)
the method rule this repository already records, broken on the most flattering number of the day.
🔴 **AND THE FIRST EXPLANATION OF THAT ZERO WAS AN INFERENCE, NOW REFUTED BY MEASUREMENT (same
day).** It read *"the resident corpus cache already removed the expensive half a pool was meant to
parallelise"* — plausible, written as an inference, and FALSE. 📐 **CPU asked of the OS, three
passes**: under the same load the SINGLE-threaded daemon burns **1,688 / 1,766 / 1,906 ms of CPU for
~1,700 ms of wall time — 1.0 CORE, saturated**, with eleven cores idle beside it. The POOLED one
burns **3,453 / 3,250 / 2,625 ms — 1.5 to 1.85 CORES**. ⇒ **the parallelism is REAL and it is
happening.** There IS expensive work, and the threads DO share it.
