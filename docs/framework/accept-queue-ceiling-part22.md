---
mode: "smart"
threshold: 111
rules: [{"pattern":"http-server.js","scope":[["listen","backlog","ECONNREFUSED","8787"],["http-lane.md","command"]],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}}]
---
# The Windows accept-queue ceiling — MEASURED 2026-09-17, do NOT re-derive any of … (22/23)
## What this does NOT license
🛑 **`LISTEN_BACKLOG = 65535` stays hygiene, NOT a remedy** — now measured, no longer argued: it
changes the depth by zero. Its retraction in `http-lane.md` was right about Windows; what that
retraction got wrong was reason ① (`maxSimultaneous = 1`), refuted above.
🛑 **Reducing the burst is still REFUSED** (fewer frames = a large skill no longer lands in one
gesture, which breaks the product's one promise).
✅ The two routes that remain, both ours, both config: **N listening ports** (measured above), or the
**`command` lane** (one process, no burst, the class absent by construction — how Codex runs).
