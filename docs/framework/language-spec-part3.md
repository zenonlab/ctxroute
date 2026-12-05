---
mode: "smart"
rank: 512
rules: [{"pattern":"language-spec.js","scope":[["ctxroute"],["toolinjects","mcpcandidates","evil","skillinjects","servers","filters"]],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"spec-differential.test.js","scope":[["ctxroute"],["toolinjects","mcpcandidates","evil","skillinjects","servers","filters"]],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}}]
---
# language-spec.js — THE INDEPENDENT MODEL (the only judge of SEMANTICS) (3/6)
✅ **ALL 4 SOURCES ARE COVERED since 2026-08-15 (㊻③)** — the judge only covered `file` (1 of 4; ㊴ lived in an uncovered source). `toolInjects` (∃ EXACT name + wildcard, never a substring) · `mcpCandidates` (the PATH is the trigger: global→specific, SAFE segments — `../evil` = zero candidate; NO filter: since 52 the global filter lives in gate.js, outside the sources' perimeter) · `skillInjects` (UNION of the 3 dimensions, `cwd` in the params of the file dimension only, filters applied EVERYWHERE — context = tool name). **+148,320** exhaustive cases, negative-checks: wildcard on an empty name · unsafe sub-tool · `servers` in all-or-nothing (= ㊴). ⚠️ The FILTERS (`filters()`) are ONE shared function: a source that "forgot" them diverges, that is the point.
⚠️ **WHAT IT WILL NEVER PROVE**: that the SPEC is what we want. That remains a human judgment — but it bears on ~40 lines of quantifiers instead of 200 lines of engine. Never sell it as a proof of absolute correctness.
⚠️ **PURE and PUBLISHABLE**: zero I/O, zero dependency, zero harness dialect, zero personal data. `npm run test:spec`.
