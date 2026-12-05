---
mode: "smart"
threshold: 111
rules: [{"pattern":"http-server.js","scope":[["listen","backlog","ECONNREFUSED","8787"],["somaxconn_hint","listen","uv_tcp_listen"]],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}}]
---
# The Windows accept-queue ceiling — MEASURED 2026-09-17, do NOT re-derive any of … (8/23)
`pending = 0` on every row. ⇒ **Windows HONOURS `SOMAXCONN_HINT`; the Microsoft page is exact end to
end.** The same call from Node yields 232. **The negative is lost between JavaScript and `listen()`,
and WHERE is still UNKNOWN** — libuv's `uv_tcp_listen` passes the raw integer (read at source), so
the loss is above it. 🛑 Do not write a cause for that until someone has opened the layer.
⚠️ **THE CONTROL IS WHAT MAKES THIS A PROOF.** A first run showed `queued=479 refused=0` with **221
attempts UNRESOLVED** in a 2.5 s window, and that is NOT evidence: a full queue that makes callers
WAIT produces the same shape. It was briefly written up as proof anyway — the pleasing reading,
chosen because it was pleasing. The long window plus a positive control that STILL refuses is what
