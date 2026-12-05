---
rules: [{"pattern":"http-server.js","scope":[["ctxroute"],["request","log.write","elapsedms","handlems","res.end","log.enabled","stat","log.md","lifecycle.record"]],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}}]
mode: "smart"
threshold: 44
---
# http-server.js — the SAME gate, served over a socket (LIVE since 2026-08-22) (8/8)
⚠️ **`logging.level: "debug"` ADDS ONE `request` LINE PER SERVED REQUEST** (2026-10-04, K) — `log.write('daemon', 'request')`, route + `elapsedMs` + `handleMs` + pid, after `res.end`. OFF by default (`log.enabled` answers false: one `stat`, 49 µs); measured on an isolated daemon +0.1 ms median per request (`log.md`). 🛑 NEVER through `lifecycle.record`: `request` is not a life event, and the always-on vocabulary must stay free of per-request names.
