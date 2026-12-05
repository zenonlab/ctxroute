---
mode: "smart"
threshold: 111
rules: [{"pattern":"http-server.js","scope":[["listen","backlog","ECONNREFUSED","8787"],["http-lane.md","listen"]],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}}]
---
# The Windows accept-queue ceiling — MEASURED 2026-09-17, do NOT re-derive any of … (4/23)
it ③ the burst method measures something other than the backlog. ⚠️ **`http-lane.md` states "libuv
passes the RAW integer to `listen()`, verified at source" — that claim was INHERITED, not re-checked
here.** If it is wrong, the vendor doc is simply correct and our route is the defect. **Accusing a
third party's official documentation requires opening the layer in between; that has not been done.**
⇒ the honest status is: **the hatch does not work from Node on this machine. WHERE it dies is
UNKNOWN.**
