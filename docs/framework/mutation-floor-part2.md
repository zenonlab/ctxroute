---
rules: [{"pattern":"mutation-floor-gate","scope":[["ctxroute"],["resolutionfloorholds","process.env.ci"]],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"stryker.conf.json","scope":[["ctxroute"],["resolutionfloorholds","process.env.ci"]],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}}]
mode: "smart"
threshold: 30
---
# mutation-floor-gate — a report that does not cover everything proves NOTHING (2/4)
added tomorrow enters the check by itself. **Never narrow it to the files that happen to be
present** — that is the hollow green rebuilt.
🛑 **TRI-STATE, NEVER A QUIET GREEN — and the first version of this gate got it WRONG.** It
reddened on ANY partial report, so it would have been RED on EVERY local run (a targeted run is
the doctrine here) — and a cell that shouts always is a cell that gets disarmed. Now: complete ⇒
JUDGED · partial in CI ⇒ **RED**, the run did not finish or the config drifted · partial locally
⇒ a **NAMED SKIP** saying how many modules of how many were covered, the same idiom
`resolutionFloorHolds` uses. ⚠️ `process.env.CI` decides, and that is not a dialect leaking into
