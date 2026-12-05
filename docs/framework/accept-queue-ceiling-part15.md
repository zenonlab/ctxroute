---
match: "http-server.js"
scope: ["listen","backlog","ECONNREFUSED","8787"]
mode: "smart"
threshold: 111
---
# The Windows accept-queue ceiling — MEASURED 2026-09-17, do NOT re-derive any of … (15/23)
faults/s) produced 0 losses — machine load is NOT the trigger"*. That test drove raw CPU. What bites
is **CONNECTION CHURN plus blocked event loops**, which is a different load entirely. ⇒ the honest
statement is *CPU load alone is not the trigger*, never *machine load is not the trigger*.
🛑 **THE METHOD RULE STANDS AND WAS BROKEN HERE**: never share a window between observation and
intervention. The agent could not separate its own traffic from the fleet's, and only the operator's
direct testimony resolved it. A passive observer (samples the kernel table, opens nothing) is the
shape that answers this without contaminating it.
