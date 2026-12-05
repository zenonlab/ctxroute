---
match: [worker-pool-pure.js, worker-pool-pure.test.js, thread-listener.test.js, server-thread.js, thread-pool-differential.test.js]
mode: smart
threshold: 30
---
# multi-core — ONE THREAD, ITS OWN SOCKETS. And sockets are not threads. (1/13)
🔴 **THE RECORDED ARCHITECTURE WAS NOT A MULTI-CORE DAEMON, AND THE OPERATOR IS WHO BROKE IT
(2026-09-19).** The plan said *"the main thread ACCEPTS, DECIDES and RESPONDS; a pool of workers
BUILDS"* — which keeps accept, parsing and the response on ONE thread. That is compute parallelism.
A real network daemon (nginx, HAProxy) has N workers that each **ACCEPT**. The question that
settled it was his: *"is it REAL multi-core, like a real HTTP daemon?"*
📐 **MEASURED, `test/thread-listener.test.js`, Windows, Node 22.15.1** — a worker thread **BINDS ITS
OWN listening socket and serves HTTP on it**; four threads take four ports, 4/4 answering; two
threads on the SAME port is **`EADDRINUSE`**. So `SO_REUSEPORT` (one port, N acceptors) is out here,
More of this doc arrives when a gesture names its subject: `multi-core-part2.md` to `multi-core-part13.md`.
