---
mode: "smart"
threshold: 30
rules: [{"pattern":"split-scope-pure.js","scope":["node:crypto"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"split-scope.test.js","scope":["node:crypto"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}}]
---
# split-scope-pure.js — an action is SPLIT once, never once per frame (5/6)
remedy is to delete the guard. What is left is observable, one case each, and a `Set` of valid
segments is the case that earns the array check its place.
🛑 **THE HASHER IS INJECTED, NEVER IMPORTED.** This module stays pure and dependency-free — the
purity rule forbids it `node:crypto` too — and the shell that owns I/O is the one allowed to own a
hash. That is also what lets every branch be driven deterministically in a test.
🛑 **FAILS TOWARDS MORE WORK, NEVER TOWARDS WRONG FRAMES**: no table, no usable hasher, a malformed
segment, or an eviction ⇒ an empty signature, which matches nothing ⇒ SPLIT. A caller unable to
produce a key keeps the historical behaviour BYTE FOR BYTE, which is what leaves the spawn lane and
