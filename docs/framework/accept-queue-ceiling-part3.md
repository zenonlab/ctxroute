---
mode: "smart"
threshold: 111
rules: [{"pattern":"http-server.js","scope":[["listen","backlog","ECONNREFUSED","8787"],["listen","-65535","-511","2147483647","uv_tcp_listen"]],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}}]
---
# The Windows accept-queue ceiling — MEASURED 2026-09-17, do NOT re-derive any of … (3/23)
THE KERNEL FROM NODE.** Microsoft: *"If set to SOMAXCONN_HINT(N) … the backlog value will be N,
adjusted to be within the range (200, 65535)"*. Node ACCEPTS the negative without throwing (measured
on v22.15.1 win32: `listen()` returns normally for `-65535`, `-511`, `0`, `2147483647`) and the depth
does not move.
🛑 **THIS IS NOT A CONTRADICTION OF THE MICROSOFT PAGE, AND MUST NEVER BE WRITTEN AS ONE.** That page
documents the Winsock C function `listen()`. What is measured here is the whole route
**JS → Node → libuv → `listen()`**, and the middle layer has NOT been inspected. Three candidates,
all still open: ① Node's JS layer normalises the value ② libuv's `uv_tcp_listen` clamps or replaces
