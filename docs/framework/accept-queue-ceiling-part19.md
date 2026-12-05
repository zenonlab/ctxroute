---
mode: "smart"
threshold: 111
rules: [{"pattern":"http-server.js","scope":[["listen","backlog","ECONNREFUSED","8787"],["http.listeners","somaxconn_hint"]],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}}]
---
# The Windows accept-queue ceiling — MEASURED 2026-09-17, do NOT re-derive any of … (19/23)
error with an indication of WSAECONNREFUSED"*. ⚠️ **The queue being FULL at that instant was still
not OBSERVED** (no standard API exposes the depth): the chain is documented and coherent, and that
last link stays an inference, written as one.
⇒ **`http.listeners` is the remedy that follows**, per-socket capacity being the one measured lever
(232 · 464 · 928). 🛑 The backlog constant and `SOMAXCONN_HINT` stay DEAD from this runtime — that
half of the burial was measured and survives untouched.
🔑 **AND THE SAME LINE KILLS "32 × N parallel sessions" TOO**: this counter is the DAEMON's, so it
already counts every client process at once. Seven parallel sessions would read ~224 here. It reads
