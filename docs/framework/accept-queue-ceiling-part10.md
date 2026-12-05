---
mode: "smart"
threshold: 111
rules: [{"pattern":"http-server.js","scope":[["listen","backlog","ECONNREFUSED","8787"],["wiring.json","wiring-generate.js"]],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}}]
---
# The Windows accept-queue ceiling — MEASURED 2026-09-17, do NOT re-derive any of … (10/23)
⇒ **SI you need more queue than 232, you DO NOT tune the backlog — you bind more ports and spread
the frame declarations across them.** The daemon already listens on two transports, so multiple
listeners is a shape the architecture has, not a new capability. And the wiring is a GENERATED
artefact (`wiring.json` → `wiring-generate.js`), so the spread is a CONFIG value: never N
hand-edited declarations, which is the 19-copies defect the generator exists to remove.
