---
mode: "smart"
threshold: 30
rules: [{"pattern":"backlog-ceiling-pure.js","scope":["listen","net.core.somaxconn","proc","http-server.js","readfilesync","backlogcapped"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}}]
---
# backlog-ceiling-pure — SAY what the kernel allows, never REFUSE to start (2/3)
🛑 **SI you touch this module, you DO NOT read the filesystem here.** `listen(2)` is
capped by `net.core.somaxconn`, and reading `/proc` is the SHELL's job
(`http-server.js`). A verdict written next to a `readFileSync` is a verdict Stryker
never mutates — this fleet's worst defect class, a green gate that measures nothing.
🛑 **UNKNOWN IS A VERDICT, NEVER A ZERO.** Off Linux the file does not exist: the
ceiling is `null` and `backlogCapped` stays false. Rendering that as `0` would
assert a measured zero about a kernel nobody read. ⚠️ But a ceiling that really IS
`0` (some containers report it) must survive as `0` and produce a cap verdict —
