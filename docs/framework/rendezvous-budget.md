---
rules: [{"pattern":"rendezvous-budget.json","scope":["ctxroute"]},{"pattern":"rendezvous-address-gate.test.js","scope":["ctxroute"]},{"pattern":"rendezvous-budget-pure.js","scope":["ctxroute"]},{"pattern":"rendezvous-budget-pure.test.js","scope":["ctxroute"]}]
mode: smart
threshold: 65
---
# rendezvous-budget.json — AN ADDRESS DECLARES ITSELF (2026-08-25) (1/5)
🛑 **AN ADDRESS IS THE ONE VALUE WHOSE DIVERGENCE SAYS NOTHING.** A host, a port, a URL, a pipe or socket name, a route of our own protocol: two processes must spell it IDENTICALLY, and when they do not there is no exception, no log, no badge — the daemon listens here, the client knocks there, and the injection simply stops. Every such literal is DECLARED here with the rendezvous it names, the value it writes, its origin and its reason.
🔴 **BORN OF THREE DEFECTS OF ONE CLASS FOUND IN A SINGLE DAY, hours apart, each by a HUMAN pulling on a thread**: the rendezvous hashed from the CODE folder (frozen daemon and working-tree clients never met, ~12 h of silence) · the PORT held as a constant in `src/hooks/http-server.js` AND as `transport.port` in `wiring.json` · the HOST, the same defect one field over. The tests written that day are INSTANCE judges: they cover those three and stay GREEN when a FOURTH is written the same way. **That is the hole this closes.**
🔑 **THE CHECK AN INSTANCE JUDGE CANNOT DO IS AGREEMENT.** Two places holding one address is not forbidden — under socket activation the OS INSISTS on holding its own copy (`ListenStream=`, `SockNodeName`/`SockServiceName`) — what is forbidden is holding two DIFFERENT ones. `daemon-http-port` has FOUR sites (the resolution default, the systemd socket, the systemd service environment, the launchd plist) and until this file existed nothing on earth compared them.
More of this doc arrives when a gesture names its subject: `rendezvous-budget-part2.md` to `rendezvous-budget-part5.md`.
