---
mode: "smart"
threshold: 111
rules: [{"pattern":"http-server.js","scope":[["listen","backlog","ECONNREFUSED","8787"],["econnrefused"]],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}}]
---
# The Windows accept-queue ceiling — MEASURED 2026-09-17, do NOT re-derive any of … (12/23)
32 per session × 7 parallel sessions = **224, against a ceiling of 232**: the operator works ON the
cliff edge, which fits every observation (worse under parallel load, clean in normal use, a LIVE
socket refusing, no irreversible state transition, Windows-only). 🛑 What would PROVE it is a
burst reproducing `ECONNREFUSED` at a measured concurrency against the real daemon. Until then this
is the best-supported theory and must not be written as a fact.
