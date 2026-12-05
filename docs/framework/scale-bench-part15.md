---
rules: [{"pattern":"scale-bench.test.js","scope":[["ctxroute"],["witness","witness_samples","witnesssample","ctx.skip","witnessinternals.sample"]],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}}]
mode: "smart"
threshold: 186
---
# scale-bench.test.js: the SLOPE at the real sizing, never a millisecond (15/20)
⚠️ **CELL H (SAME PUSH) — A WITNESS BEFORE SCALE-A/B/D, NOT INSIDE E/F/G**: three full local runs of this suite produced DIFFERENT red sub-sets each time, some crossing a bar purely from machine load. `witness()` runs `WITNESS_SAMPLES` (9) pure-CPU samples (`witnessSample`, no I/O, no store, no lock) and computes their inter-quartile ratio; `iqr >= WITNESS_NOISE_BAR` (1.5, a NAMED constant independent of MARGE/BAR_CONC/BAR_CONT on purpose) ⇒ `ctx.skip('UNMEASURED: …')`, never a red, never a silent green. The seam for its own SEEN RED (`witnessInternals.sample`, sabotaged in memory) proves BOTH directions: a stable witness lets a real defect redden, an engineered-unstable one forces `loaded === true` regardless of the real machine.
