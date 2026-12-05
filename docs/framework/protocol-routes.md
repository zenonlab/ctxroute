---
match: [protocol-routes-pure.js, protocol-routes-pure.test.js]
mode: smart
threshold: 30
---
# protocol-routes-pure.js — the route names of our protocol, ONE owner (1/2)
✅ **FIVE ROUTES SINCE 2026-10-23**: `/mod` is the SAME gate asked by the Claude Code mod in one whole answer (`mod-gate.md`). It is NOT a new handler: `handle()` runs the frames' path with three declared differences. A client reaching it is `src/hooks/mod-endpoint.js`, never a URL typed in the mod.
🔴 **THE FOURTH DEFECT OF THE ADDRESS FAMILY, CLOSED 2026-08-25.** `/purge`, `/turn`, `/emit` were constants of `src/hooks/http-server.js` AND hand-written strings in `ctxroute-reset.js`, `turn-count.js`, `session-inject.js`; `/pretool` was written in `src/hooks/state-client.js` AND as `transport.path` in `wiring.json`. Same shape as the rendezvous, the port and the host — one truth in two places, compared by nothing.
🛑 **A MISSPELT ROUTE DOES NOT 404, AND THAT IS THE WHOLE POINT.** The daemon serves the GATE route for any path it does not recognise — deliberately, so an older client stays byte-identical — so a divergence is ANSWERED: a purge purges nothing, a turn goes uncounted, a session queue is served by the gate. In silence, with nothing red.
🛑 **A CLIENT NEVER READS A ROUTE OFF `http-server.js`**: that would pull a long-lived server's module graph (`net`, the store, the watcher) into a hook spawned at every gesture. The owner knows NOTHING — no `fs`, no `path`, no `process`.
🛑 **NO LOCAL ALIAS PER ROUTE** (`const ROUTE_PURGE = ROUTES.purge`): it reads well and it is exactly the shape `rendezvous-address-gate` hunts for, a name that looks like the owner of an address. Read the table where it is used.
More of this doc arrives when a gesture names its subject: `protocol-routes-part2.md`.
