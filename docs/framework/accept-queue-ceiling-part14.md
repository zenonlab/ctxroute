---
mode: "smart"
threshold: 111
rules: [{"pattern":"http-server.js","scope":[["listen","backlog","ECONNREFUSED","8787"],["time_wait","http-lane.md"]],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}}]
---
# The Windows accept-queue ceiling — MEASURED 2026-09-17, do NOT re-derive any of … (14/23)
4 seconds at a time**. ⇒ the daemon accepted more slowly, its 232-deep queue backed up, and a
32-frame action arriving as one block overflowed it. **That is an accidental REPRODUCTION of the
production defect, and it is the measurement the file was still missing.**
⚠️ **ELIMINATED AT THE SAME MOMENT, measured right after burning ~10,000 connections**: ephemeral
port exhaustion — **125 in use of 64,511**, 32 in `TIME_WAIT`. Windows recycles them fine. The
obvious contamination vector is dead, which is what makes the reproduction credible rather than
merely coincident.
🛑 **AND IT REFUTES A LINE IN `http-lane.md`**: *"a 150 s sustained CPU load (86 % peak, 26,000 page
