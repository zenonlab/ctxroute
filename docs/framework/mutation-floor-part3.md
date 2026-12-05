---
rules: [{"pattern":"mutation-floor-gate","scope":[["ctxroute"],["--force","--mutate"]],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"stryker.conf.json","scope":[["ctxroute"],["--force","--mutate"]],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}}]
mode: "smart"
threshold: 30
---
# mutation-floor-gate — a report that does not cover everything proves NOTHING (3/4)
the engine: it is a TEST asking which authority it runs under, and only the CI can hold a
complete report.
⚠️ **A TARGETED RUN CANNOT VERDICT.** `--mutate <file>` answers about THAT file only; the
authority is a COMPLETE report (CI, or `--force` with no `--mutate`). A score read off a partial
report is a memory, not a measurement.
⚠️ **THE CACHE LIES IN BOTH DIRECTIONS, both measured the same day**: it hid 14 modules, and it
carried a `coveredBy: []` on a mutant that a manual sabotage proved perfectly killable. Trust the
CI over any local score, and read `Ran N tests per mutant` plus the `timed out` count BEFORE any
