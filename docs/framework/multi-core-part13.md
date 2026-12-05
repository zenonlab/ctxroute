---
mode: "smart"
threshold: 30
rules: [{"pattern":"worker-pool-pure.js","scope":["auto","econnrefused"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"worker-pool-pure.test.js","scope":["auto","econnrefused"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"thread-listener.test.js","scope":["auto","econnrefused"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"server-thread.js","scope":["auto","econnrefused"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"thread-pool-differential.test.js","scope":["auto","econnrefused"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}}]
---
# multi-core — ONE THREAD, ITS OWN SOCKETS. And sockets are not threads. (13/13)
⚠️ **DEFAULT `0` — NO POOL, i.e. today's behaviour BYTE FOR BYTE.** `auto` follows nginx's published
convention and resolves to HALF the cores, capped at 8: this daemon shares its machine with the
harness, sixteen MCP servers and the agents themselves, so taking every core starves the very
clients it serves.
🛑 **THE ACCEPTANCE CRITERION IS THE FACADE, NOT THE SPEED** (operator, binding): identical to the
BYTE for the agents, the inside free. And never sell threads as the cure for the `ECONNREFUSED` —
those come from a slow CLIENT, established on 200 stalls where 100 % of the time is the body wait.
