---
mode: "smart"
threshold: 35
rules: [{"pattern":"http-daemon-lifecycle.test.js","scope":["http-server.js"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}}]
---
# http-daemon-lifecycle.test.js — the daemon lives for weeks, or it does not ship (3/4)
🛑 **A LEAK IS NEVER PROVEN ABSENT BY A TEST — this suite is a FLOOR.** It catches what retains on the HAPPY path; the vicious ones retain a few bytes on a RARE event and surface after weeks. The real assurance is the STRUCTURAL audit at the top of `http-server.js` — inherit it, never redo it. 🔴 That audit produced TWO FALSE ALARMS, kept as a warning: "an aborted request leaves a pending promise" and "writing to a closed socket kills the process" were both REFUTED by measurement. The guards stay, but **never describe them as fixes for an observed defect** — reading finds candidates, only measurement promotes one.
📐 **EXACT COUNTS BEAT THE SLOPE, AND BOTH ARE KEPT.** The slope weighs BYTES, where the collector and a neighbour process both have a vote. Cell ⑤ counts INTEGERS that must be EQUAL after 1 request and after 501 — listeners, active handles, module-cache entries — seen RED at exactly 1.000 listener per request. ⚠️ Its client uses an agent capped at ONE socket: with Node 19+ keep-alive defaults the handle count otherwise depends on timing. **An exact count must not rest on a default.**
