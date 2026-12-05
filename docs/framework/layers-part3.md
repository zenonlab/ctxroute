---
rules: [{"pattern":"layers.json","scope":[["ctxroute"],["path","child_process","dependency-cruiser","eslint-plugin-boundaries","sheriff","ast-grep","files","ignores","severity","ast-grep.github.io","astgrep.com"]],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"layers-gate.test.js","scope":[["ctxroute"],["path","child_process","dependency-cruiser","eslint-plugin-boundaries","sheriff","ast-grep","files","ignores","severity","ast-grep.github.io","astgrep.com"]],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}}]
mode: "smart"
threshold: 32
---
# layers.json — THE CAPABILITIES × LAYERS TABLE (2026-08-06) (3/3)
⚠️ **IMPORTS ARE NOT HERE**: `fs`/`path`/`child_process`/harness modules = `dependency-cruiser`, already in place. NEVER duplicate them (two tools for one invariant = divergence). This gate covers ONLY the GLOBALS. Tools REJECTED (measured): `eslint-plugin-boundaries` and `Sheriff` do MODULE boundaries, so nothing more, at the price of ESLint as a new dependency.
⚠️ **Official `ast-grep` doc**: `files`/`ignores` (Array&lt;Glob&gt;) + `severity` ∈ hint|info|warning|error|off. ⚠️ `ast-grep.github.io` **301-REDIRECTS** to `astgrep.com` — the old URL lingers in every tutorial.
⚠️ **WHAT IT DOES NOT DO**: find a logic bug, a false invariant, a bad product choice. That is the job of tests and mutation. It closes ONE class — the one that escapes everything else.
