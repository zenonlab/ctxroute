---
mode: "smart"
threshold: 111
rules: [{"pattern":"http-server.js","scope":[["listen","backlog","ECONNREFUSED","8787"],["peakconn"]],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}}]
---
# The Windows accept-queue ceiling — MEASURED 2026-09-17, do NOT re-derive any of … (21/23)
problem.
🔑 **AND THE REAL SHAPE IS UNCHANGED SINCE 2026-09-02**: the daemon is ALIVE, answers a probe with
`HTTP 200` at the same second, and spends 9.3 s waiting for a client body — while the harness's
connections are refused BEFORE reaching it. Cause still OPEN. Whoever picks this up: the instrument
is now in place, so start by reading `peakConn` rather than rebuilding a theory.
