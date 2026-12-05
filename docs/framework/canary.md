---
rules: [{"pattern":"canary.js","scope":["ctxroute"]},{"pattern":"canary-check.js","scope":["ctxroute"]},{"pattern":"canary.test.js","scope":["ctxroute"]},{"pattern":"canary-check.test.js","scope":["ctxroute"]}]
mode: smart
---
# canary — the ONLY witness that watches the OTHER END of the pipe (1/6)
⚠️ **EVERYTHING ELSE TESTS ITSELF.** The doctor spawns OUR hook with OUR payload and checks OUR output — blind to the only remaining risk: that the HARNESS changes its mind (renamed fields, `additionalContext` no longer consumed). Then the hooks fail open silently, the doctor stays GREEN, and nothing reaches the agent any more.
⚠️ **THE VERDICT = "we EMITTED N times, did it ARRIVE?"** — numerator `[source: …]` in the transcript (OUR mark), denominator = `emission-core.emissionCount` (OUR counter). ONE single trace is enough to prove the channel is alive; we NEVER compare received vs expected.
More of this doc arrives when a gesture names its subject: `canary-part2.md` to `canary-part6.md`.
