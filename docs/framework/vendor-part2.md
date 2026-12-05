---
mode: "smart"
threshold: 30
rank: 541
rules: [{"pattern":"vendor-deadline.js","scope":[["ctxroute"],["paths.fleethooksdir","main","os.homedir","ctxroute_fleet_hooks_dir","vendor_target_dir"]],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"vendor-deadline.test.js","scope":[["ctxroute"],["paths.fleethooksdir","main","os.homedir","ctxroute_fleet_hooks_dir","vendor_target_dir"]],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"deadline-vendor.test.js","scope":[["ctxroute"],["paths.fleethooksdir","main","os.homedir","ctxroute_fleet_hooks_dir","vendor_target_dir"]],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"hooks-fleet-gate.test.js","scope":[["ctxroute"],["paths.fleethooksdir","main","os.homedir","ctxroute_fleet_hooks_dir","vendor_target_dir"]],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}}]
---
# vendor-deadline.js + fleet gates — vendoring the deadline (2/2)
⚠️ The TARGET directory comes from `paths.fleetHooksDir()`, resolved LAZILY inside `main()` — never a local `os.homedir()` and never a module-level const. This script WRITES there: a second definition of that path would arm the wrong fleet in silence. Override = `CTXROUTE_FLEET_HOOKS_DIR` (tests/doctor only; `VENDOR_TARGET_DIR` retired 2026-08-21).
⚠️ ROOT ABSENT = NAMED REFUSAL, exit 1, naming the address AND its origin (the test override or `paths.fleetHooksDir()`) — a stale override and a moved home are two different bugs. NEVER a fallback to a plausible path: vendoring into the wrong root arms a fleet nobody runs while reporting success.
`npm run test:fleet` = fleet gate + drift + proof on a copy. Outside `npm test` (slow spawns).
