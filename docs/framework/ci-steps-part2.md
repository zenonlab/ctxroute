---
mode: "smart"
threshold: 30
rules: [{"pattern":"ci-steps-pure","scope":["command","mutate","mutation.yml","paths:","ci-steps-pure.js","run:","ci-steps-pure.test.js","mutation-workflow-gate.test.js","ci_steps","mutation-floor-gate.test.js"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}}]
---
# ci-steps-pure.js / tools/ci.mjs — the CI is ONE local command (CLAUDE.md §Tests&… (2/2)
⚠️ **Binaries are called LOCALLY, never through `npx`**, except the mutation-floor-gate step's LOGICAL command (`command`) which stays `npx vitest run mutation-floor-gate.test.js` — the TEXT compared against the workflow never changes; only its LOCAL execution (`localBinary: ./node_modules/.bin/vitest run ...`) avoids `npx` reaching the network when a package is absent (measured, paid for elsewhere in this repo).
🛑 **Never wired into the permanent Stryker `mutate`/`mutation.yml` `paths:`** — this module's mutation coverage is proven by a ONE-OFF targeted `--mutate src/ci-steps-pure.js` run (never the exhaustive), because the 3 workflows' `paths:` blocks are DELIBERATELY untouched by this mission (CLAUDE.md instruction: only their `run:` lines move). Its dedicated suite is `test/ci-steps-pure.test.js`.
⚠️ **`test/mutation-workflow-gate.test.js`'s per-file-floor cell now reads `CI_STEPS`, not the workflow text** — the literal `mutation-floor-gate.test.js` string moved OUT of `mutation.yml` (which now only calls `npm run ci:mutation`) and INTO `CI_STEPS`. Reading the old workflow text for that literal would always fail after this migration, not because the floor stopped running.
