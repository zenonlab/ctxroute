---
mode: "smart"
threshold: 30
rank: 370
rules: [{"pattern":"stryker.conf.json","scope":[["ctxroute"],["*.test.js","[a-za-z0-9_-]+","reports",".stryker-tmp",".dependency-cruiser.json","includeonly","check:deps","jsconfig.json","paths","string_decoder"]],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":".dependency-cruiser.json","scope":[["ctxroute"],["*.test.js","[a-za-z0-9_-]+","reports",".stryker-tmp",".dependency-cruiser.json","includeonly","check:deps","jsconfig.json","paths","string_decoder"]],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":".jscpd.json","scope":[["ctxroute"],["*.test.js","[a-za-z0-9_-]+","reports",".stryker-tmp",".dependency-cruiser.json","includeonly","check:deps","jsconfig.json","paths","string_decoder"]],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}}]
---
# stryker.conf.json / .dependency-cruiser.json / .jscpd.json — invariants (2/3)
⚠️ Property tests EXCLUDED from the Stryker runner (slow, non-deterministic) ⇒ any guard proven by a property MUST have its deterministic case in `*.test.js`, otherwise its mutant survives and the score lies.
⚠️ A test must NEVER derive its expectation from the value it checks: `for (const m of MODES)` mutated WITH the code → invisible mutant. CONTRACT values = written HARDCODED in the test.
⚠️ REDUNDANT guard = equivalent mutant: avoid it BY CONSTRUCTION, never test it. (The parser's `#` check was already covered by the `[A-Za-z0-9_-]+` regex → removed, 3 mutants gone and simpler code.)
⚠️ Truly equivalent mutant (message wording) ⇒ TARGETED `// Stryker disable StringLiteral` + a comment that justifies it. NEVER extend a disable to LOGIC; never couple a test to an internal Stryker string (breaks on tool upgrade).
⚠️ `"incremental": true` served a STALE result (2026-07-15): suspicious score ⇒ purge `reports/` + `.stryker-tmp/` BEFORE concluding. The cache lies in BOTH directions.
`.dependency-cruiser.json`: new `.js` ⇒ add it to `includeOnly`, otherwise `check:deps` does not see it (silent false negative). Purity gated: lib-pure, sources/, frontmatter · Autonomy gated: deadline, stdin-json, paths.
`jsconfig.json` (㉑, 2026-08-16): tsc --checkJs via `npm run check:types`, ratchet 0 error. WITHOUT noImplicitAny/strictNullChecks (pragmatic JS level); `paths` redirects `string_decoder` to the builtin types (an npm package 1.1.1 from HOME shadows the builtin via @types/node — 53 false errors otherwise).
