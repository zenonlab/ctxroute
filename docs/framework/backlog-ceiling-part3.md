---
mode: "smart"
threshold: 30
rules: [{"pattern":"backlog-ceiling-pure.js","scope":["start","lifecycle-log-pure.js","accept-queue-ceiling.md"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}}]
---
# backlog-ceiling-pure — SAY what the kernel allows, never REFUSE to start (3/3)
the two cases look alike and are not.
⚠️ **FIELDS ON `start`, NEVER A NEW EVENT.** That event fires exactly once per
process life, so the journal's ceiling is untouched. Adding an event here means
editing the closed vocabulary in `lifecycle-log-pure.js` and facing its cell.
📐 Figures, method and the dead hypotheses: `accept-queue-ceiling.md`.
