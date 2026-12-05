---
match: [doctor.js, doctor.test.js, doctor-wiring-pure.js, doctor-wiring-pure.test.js]
scope: [ctxroute]
mode: smart
threshold: 170
rank: 356
---
# doctor.js / doctor-wiring-pure.js / doctor.test.js — dead-man switch (1/16)
⚠️ REASON TO EXIST: a dead PreToolUse hook is INDISTINGUISHABLE from an absent hook (no error, no log — just no more injected docs). Already experienced 2× on 2026-07-15. Wired on SessionStart (`--quiet --settings ...`): silent if alive, screams if dead.
NEVER make it fail-open like the hooks: a hook MUST be silent/non-blocking, a DIAGNOSTIC MUST scream (exit≠0 + stderr). Opposite roles, never merged.
⚠️ Every probe proves a REAL EFFECT (context injected, store incremented, stores CLEARED), NEVER a plain exit 0 — hole closed 2026-07-19: the reset was checked as "exits without crashing"; a mute exit-0 stub was indistinguishable from a live reset (negative-check 3f proves it). New probe = set the 3 stores → reset → require their ABSENCE.
NEVER delete the NEGATIVE cases of `doctor.test.js` (real sabotage on a tmpdir COPY): a dead-man switch never triggered = false confidence. Green on a healthy repo proves NOTHING.
`--quiet` reduces ONLY the success output — a failure always screams, quiet or not.
The probe isolates itself via `CTXROUTE_CONFIG_PATH`/`DOCS_DIR`/`STATE_DIR` (tmpdir): it must NEVER touch the shipped files (case 6 checks this).
More of this doc arrives when a gesture names its subject: `doctor-part2.md` to `doctor-part16.md`.
