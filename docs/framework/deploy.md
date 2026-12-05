---
match: [deploy.js, deployed-scan.js, deploy-pure.js, deploy-pure.test.js, deploy.test.js]
scope: [ctxroute]
mode: smart
threshold: 37
---
# deploy.js / deployed-scan.js / deploy-pure.js — reconciles production FROM the working tree (1/3)
⚠️ REASON TO EXIST: `tools/doctor.js --deployed <dir>` already SAYS whether the deployed copy diverges from this repository (`deployedDriftVerdict`). It never RECONCILES — reading a drift and copying the files by hand is manual toil, and manual toil is exactly what this project exists to eliminate. `npm run deploy -- --deployed <dir>` is the geste that closes the loop.
🛑 THE SHELL (`tools/deploy.js`) DECIDES NOTHING. Every branch — refuse / do nothing / copy — is decided by `src/deploy-pure.js`, a PURE module (zero `fs`/`path`/`child_process`, Stryker-mutated, sealed by `deploy-pure-must-stay-pure`). The shell only MEASURES three facts (`git status --porcelain`, the fast test suite's exit code, the deployed-drift verdict), calls `planDeploy`, and EXECUTES its plan. A decision written in the shell would sit outside Stryker's reach — the fleet's worst defect class, a green gate that sees nothing.
⚠️ **THE SCAN IS SHARED, NOT DUPLICATED**: `src/deployed-scan.js` (`git ls-files src` + the paired repo/deployed hashing, line endings normalised before hashing) is the SAME module `tools/doctor.js --deployed` uses. Extracted 2026-09-03 out of `doctor.js`'s `checkDeployed()` for exactly this reason — two copies of that reading would be two truths that diverge, the exact class this repo fights everywhere else.
More of this doc arrives when a gesture names its subject: `deploy-part2.md` to `deploy-part3.md`.
