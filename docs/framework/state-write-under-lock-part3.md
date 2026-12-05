---
mode: "smart"
threshold: 31
rules: [{"pattern":"state-write-under-lock-gate.test.js","scope":["withlock","store-resolve.doclockdir","turnlockdir","daemon-is-a-cache.test.js"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}}]
---
# state-write-under-lock-gate — the queue invariant is no longer carried by prose (3/3)
- 🛑 **THE STATIC RULE PROVES A LOCK IS HELD, NEVER THAT IT IS THE RIGHT ONE.** `withLock(otherDir, …)` passes it and protects nothing. The ADDRESS has one owner, `store-resolve.docLockDir` / `turnLockDir`, and a behavioural cell (`daemon-is-a-cache.test.js` ⑤) checks it is held AT the instant of the write.
- ⚠️ `ast-grep scan` **exits non-zero on any match**: that is a FINDING, not a tool failure — read stdout, never let it throw, or every defect would be reported as "tool broken".
