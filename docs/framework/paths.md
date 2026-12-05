---
match: [paths.js, declared-paths-pure.js, declared-paths-pure.test.js, declared-paths.test.js, fleet-hooks-path.test.js, source-adapters.js]
scope: [ctxroute]
exclude: [protected-paths.json]
mode: smart
threshold: 101
rank: 355
---
# paths.js — single source of paths (1/9)
⚠️ EVERY runtime path (config/docs/state) is declared HERE, once. NEVER redo an ad-hoc `path.join(__dirname,'state')` in a hook: `stateDir` was duplicated identically in inject.js AND reset.js — two copies of one truth that diverge silently (the reset would target another folder, with no visible error).
LAZY resolution mandatory (`paths.stateDir()` at call time, never frozen in a const at load) — otherwise the env vars set by the parent at spawn are ignored.
More of this doc arrives when a gesture names its subject: `paths-part2.md` to `paths-part9.md`.
