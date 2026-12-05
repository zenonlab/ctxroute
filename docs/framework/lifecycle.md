---
match: [lifecycle-pure.js, lifecycle-pure.test.js, daemon-ensure.js, daemon-ensure.test.js, daemon-idle-exit.test.js]
mode: smart
threshold: 30
---
# lifecycle — WHEN THE DAEMON RUNS, AND WHO STARTS IT (2026-09-29) (1/4)
🔑 **ONE PRODUCT, ONE SETTING, DEFAULTS THAT DEPEND ON WHERE IT RUNS** — `http.lifecycle`: `auto` (default) · `on-demand` · `login`, plus `http.idleSeconds` (default 1800). `auto` resolves on what a RESTART depends on: Linux and macOS ⇒ `on-demand` (the OS holds the socket, the next connection starts a fresh daemon); EVERY Windows edition ⇒ `login`. 🔴 **Windows desktops were `on-demand` for one evening and a live proof refuted it (2026-09-30)**: with a security suite pausing Task Scheduler, a daemon that left on idle could not be restarted — the scheduler answered "the task is disabled". A running daemon survives a disabled task; an idle one cannot come back. `on-demand` stays an explicit Windows opt-in, never the default — cell ④ of `lifecycle-pure.test.js` keeps it that way. Every tool shipped to both servers and consumers (Ollama, Tailscale, PostgreSQL) does this — never two editions.
📐 **IDLE COSTS NO CPU, IT COSTS MEMORY** — measured 2026-09-29: an idle Node HTTP server burns 0 ms of CPU over 15 s, with or without the event-loop histogram; the production daemon held ~300 MB with 4 threads. `on-demand` exists to give that memory back on a consumer machine, never to "save compute".
More of this doc arrives when a gesture names its subject: `lifecycle-part2.md` to `lifecycle-part4.md`.
