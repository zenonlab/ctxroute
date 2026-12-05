---
match: ci-steps-pure
mode: smart
threshold: 30
---
# ci-steps-pure.js / tools/ci.mjs — the CI is ONE local command (CLAUDE.md §Tests&CI, 2026-08-29) (1/2)
🔑 **SINGLE SOURCE of what each group (unit/coupling/mutation/spec) runs = `CI_STEPS` in `src/ci-steps-pure.js`.** `tools/ci.mjs` executes it for real (`npm run ci` / `npm run ci:<group>`); `test.yml`/`mutation.yml`/`spec-tlc.yml` call NOTHING but `npm ci` and `npm run ci:<group>` — never a bare `npm run test:all` again in a `run:` line.
⚠️ **SCOPE = exactly 3 workflows.** `service-units.yml` is EXCLUDED BY NAME, in `test/ci-steps-gate.test.js`: it installs REAL systemd/launchd services on Linux AND macOS runners with real supervisors — a Windows station cannot prove that job, and routing it through the local command would fabricate a false green. Never fold it in.
🛑 **`test/ci-steps-gate.test.js` checks TWO directions**: ① no workflow step escapes `npm ci`/`npm run ci`/`npm run ci:<KNOWN group>` (a bare `npm test`, a third-party command, an invented group = NAMED red) ② every group of `CI_STEPS` is called by at least one job (a job silently removed must not leave a group orphaned). Scope is DERIVED from disk (`readdirSync` on `.github/workflows/`), never a hand-written list — a 4th workflow enters the net by itself.
⚠️ **`tools/ci.mjs` NEVER stops at the first red** — it runs every step of the active group(s) to the end, `stdio:"inherit"` (zero pipe before reading an exit code), and reports ONE final exit code + a per-step summary. That is what plays the role the old `if: always()` GitHub Actions flag used to play for the mutation job's per-file floor step — the guarantee moved from a YAML flag to the runner's own control flow, checked on `tools/ci.mjs`'s source in `test/mutation-workflow-gate.test.js`.
More of this doc arrives when a gesture names its subject: `ci-steps-part2.md`.
