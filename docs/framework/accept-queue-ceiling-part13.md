---
match: "http-server.js"
scope: ["listen","backlog","ECONNREFUSED","8787"]
mode: "smart"
threshold: 111
---
# The Windows accept-queue ceiling — MEASURED 2026-09-17, do NOT re-derive any of … (13/23)
## 🔴 IT WAS REPRODUCED BY ACCIDENT, AND THE OPERATOR IS THE ONE WHO SAW IT (2026-09-17)
While the benches above were running, the production daemon on port 8787 started refusing — bursts
of **14, 18, 20, 22 and 24** losses, i.e. 32-frame actions losing two thirds of their frames. The
agent was about to report "the phenomenon reproduced itself, free of charge"; **the operator said
plainly that it happened DURING the runs.** That is the correct reading, and it inverts the value of
the observation.
🔑 **THE BENCHES NEVER TOUCHED PORT 8787** (ports 19000-26000, a throwaway server). What they DID do
is open thousands of connections and run processes that **deliberately blocked their event loop for
