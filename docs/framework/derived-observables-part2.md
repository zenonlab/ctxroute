---
mode: "smart"
threshold: 30
rules: [{"pattern":"derived-observables.js","scope":["commandpaths","commandcwd","protect-files","mordants"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"derived-observables.test.js","scope":["commandpaths","commandcwd","protect-files","mordants"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}}]
---
# derived-observables.js — the facts we DERIVE, as a REGISTRY (2/2)
🔴 **THE 10th DEFECT OF THE SAME FAMILY LIVES HERE.** `commandPaths` glues the directory to EVERY following word, so a project name merely QUOTED after a `cd` becomes a plausible path OF that project and triggers its skill. Measured: **13,910 shell actions, 6,336 with a `cd` (46 %), 402,734 fabricated paths, up to 1,740 for one command** — one of which delivered a FOREIGN project's 90 KB skill into an unrelated session. `keys: {match:["-command"]}` shuts the raw text; the reconstruction reopens the window.
🛑 **REMOVING THE RECONSTRUCTION WAS PROPOSED AND REFUSED** (maintainer, 2026-08-20): it serves the awkward cases, and dropping a capability to close a case is a REGRESSION. We CUT IN TWO, never REMOVE. Price of dropping it, measured over 8,000 real actions: **20 injections out of 5,978 (0.33 %)**.
⚠️ **The directory is a PREFIX of every reconstructed path** ⇒ declaring it is decision-neutral by default, and dropping ONLY `commandCwd` changes nothing while the reconstruction lives. The pair an entry actually writes is `["-command", "-commandPaths"]`.
⚠️ **Known limit, MEASURED not assumed**: a directory containing a SPACE derives nothing (the capture stops at the first blank). Inherited from `protect-files` — widening it is a DIFFERENTIAL question, never a "fix".
⚠️ **Registry ORDER is part of the contract**: it fixes the candidate order, hence the `mordants` an `exclude` sees. Reordering is a behaviour change — replay the exhaustive differential.
