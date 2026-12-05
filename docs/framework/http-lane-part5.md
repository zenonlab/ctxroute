---
rules: [{"pattern":"http-server.js","scope":[["ctxroute"],["econnrefused","daemon-ensure.js","on-demand","activity","lifecycle.md","command","http"]],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}}]
mode: "smart"
threshold: 44
---
# http-server.js — the SAME gate, served over a socket (LIVE since 2026-08-22) (5/8)
🛑 **EXIT CODE 90, for portability not style**: a supervisor restarts on FAILURE only. 🔴 It was 75 for one hour and 75 is a TRAP — systemd's own manual declares *"Exit status 75 (TEMPFAIL), 250 … are considered clean service terminations"*, so copying a manual's example would have turned the stale-code restart into "job done". 90 sits outside every alias: impossible by construction, not discouraged by a warning.
⚠️ **NOTHING HERE INFERS LIVENESS.** No health probe, no heartbeat, no timeout as a verdict — a dead socket answers `ECONNREFUSED` instantly, and death is an OS EVENT. 🛑 The hook must NEVER start the daemon: that is how orphans are born, and it is the OS's job. ✅ It may ASK the OS supervisor (2026-09-29): `daemon-ensure.js` runs the Windows task (a no-op while it runs), and an `on-demand` daemon leaves on idle — 🛑 SI you add a server, lane or thread here, you MUST hand it `activity`, or the daemon leaves while it serves (`lifecycle.md`).
🔴 **NO DAEMON = TOTAL SILENCE, MEASURED.** Nothing listening ⇒ the tool runs normally, no error surfaces, the agent never learns it acted without its knowledge. **There is NO fallback**: a declaration is `command` OR `http`, never both. 🛑 Never repeat "no connection ⇒ we fall back to spawn" — an inference, and false.
