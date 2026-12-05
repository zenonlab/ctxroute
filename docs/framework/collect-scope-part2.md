---
mode: "smart"
threshold: 30
rules: [{"pattern":"collect-scope-pure.js","scope":["wsaeconnrefused","http-lane.md","pretool-core.run","collect","store","withlock","collectall"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"collect-scope.test.js","scope":["wsaeconnrefused","http-lane.md","pretool-core.run","collect","store","withlock","collectall"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}}]
---
# collect-scope-pure.js — the corpus is COLLECTED once per ACTION, never per frame (2/4)
a millisecond it accepts nobody and does not drain its sockets — and Windows then answers
`WSAECONNREFUSED` on a listening socket that is perfectly alive (`http-lane.md`). The same fix one
layer down took lost connections from 30 of 384 to 2, then to zero in production.
🛑 **THE MEMOISATION IS THE SHELL'S, NEVER THE CORE'S.** `pretool-core.run` takes a `collect`
argument exactly as it takes `store` and `withLock` — only a LONG-LIVED process can know that two
requests belong to ONE action. Absent it falls back to `collectAll`, i.e. the spawn lane and every
differential BYTE FOR BYTE (extension contract §6). **Never an environment variable**: inherited by
children, so one leak hands a spawned hook another process's collector.
