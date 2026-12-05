---
rules: [{"pattern":"ctxroute-config.json","scope":["ctxroute"],"rank":359},{"pattern":"config-gate.test.js","scope":["ctxroute"],"rank":360},{"pattern":"legacy-mcp-inject.test.js","scope":["ctxroute"],"rank":361},{"pattern":"ctxroute-config.schema.json","rank":567}]
mode: smart
threshold: 73
rank: 359
---
# ctxroute-config.json / config-gate.test.js — invariants (1/8)
⚠️ REAL BUG (2026-07-15, present since the 1st commit): the committed config contained test FIXTURE residue (`filterMode:"whitelist"`, `filterList:["testserver999"]`) → framework running but injecting NOTHING for stripe/odoo, SILENTLY, for days. Cause: the integration tests wrote into the REAL file and "restored the original" — which was already polluted.
NEVER let a test write into `ctxroute-config.json`: tests pass `CTXROUTE_CONFIG_PATH` (throwaway tmpdir). That env var is RESERVED for tests.
NEVER delete/loosen `config-gate.test.js` — it is the dead-man switch: every server having a `docs/mcp/{server}.md` MUST be covered by the shipped config. A hook that never injects is indistinguishable from an absent hook.
Shipped config: `enabled` not false, global `mode` never `"dumb"` (debug fixture; a DOC in dumb stays legitimate — via ITS frontmatter, e.g. stripe.md).
⚠️ `servers` = subToolParam ONLY (never a per-server cadence). Per-DOC cadence lives in its frontmatter; per-CATEGORY cadence in `defaults.{file|mcp|skill|tool}` (2026-08-04) — keys DERIVED from the ADAPTERS' `id` plus the session corpus (`sources/session.js` `SOURCE_ID`, 2026-10-07), negative-check in both directions. `defaults.session` admits EXACTLY the settings whose registry `atStart` is `true` (today `category`), derived, never listed. Keys allowed in an MCP doc: `mode`/`threshold`/`driftUnit`/`note`/`enforce`.
⚠️ **`enforce` (2026-08-05)**: boolean allowed in `defaults.{source}` AND in a `skills` entry. **NO global tier** (deliberate: a global block would refuse the 1st action of every session). Setting it on a WHOLE category is DISCOURAGED.
More of this doc arrives when a gesture names its subject: `config-gate-part2.md` to `config-gate-part8.md`.
