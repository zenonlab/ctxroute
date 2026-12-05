---
rules: [{"pattern":"commit-msg-leak.js","scope":[["ctxroute"],["require","import","verdict","scan","refusal","unavailable"]],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"commit-msg-leak.test.js","scope":[["ctxroute"],["require","import","verdict","scan","refusal","unavailable"]],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}}]
mode: "smart"
threshold: 25
---
# commit-msg-leak.js — the published MESSAGE is scanned too (2026-08-27) (3/5)
top-level `require`/`import` of it used to CRASH at LOAD time everywhere but the maintainer's
machine: `tsc` could not resolve its types, and every test file importing it became a FAILED SUITE
in CI, not individual assertions. ✅ **PRESENT ⇒ unchanged, byte-for-byte** — `verdict()` calls the
real `scan()`. **ABSENT ⇒ this module still LOADS** (the `require` is wrapped in try/catch) and
`verdict()` returns `{violations: [], unavailable: true}` — a NAMED state, never a silent
`violations: []` read as "nothing to see". `refusal()` REFUSES on `unavailable` too, loudly naming
the missing package — 🛑 **NEVER treat a missing matcher as permission to let a commit through**:
this is the anti-leak gate for a PUBLIC repository's history, and a silent green here is
