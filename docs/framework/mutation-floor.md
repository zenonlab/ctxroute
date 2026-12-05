---
rules: [{"pattern":"mutation-floor-gate","scope":["ctxroute"]},{"pattern":"stryker.conf.json","scope":["ctxroute"]}]
mode: smart
threshold: 30
---
# mutation-floor-gate — a report that does not cover everything proves NOTHING (1/4)
🔴 **THE HOLLOW GREEN, MEASURED 2026-08-30, AND IT HAD LASTED WEEKS.** The per-file floor judged
the files it FOUND in `reports/mutation.json`. Every local run is `--mutate <one file>`, so the
report only ever held what the incremental cache already knew: **28 files against the 42 that
`mutate` declares**. The 14 others were not green — they were ABSENT, and nothing said so. The
CI, which mutates everything, reported **177 survivors across five of them** on the same commit
where this gate was GREEN locally.
🛑 **㉞bis CLOSES IT AND IS DERIVED FROM THE CONFIG**: every entry of `stryker.conf.json`
`mutate` must appear in the report, or the cell is RED and NAMES the missing modules. A module
More of this doc arrives when a gesture names its subject: `mutation-floor-part2.md` to `mutation-floor-part4.md`.
