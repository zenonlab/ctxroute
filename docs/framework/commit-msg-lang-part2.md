---
mode: "smart"
threshold: 30
rules: [{"pattern":"commit-msg","scope":[["ctxroute"],["fixup!","commit-msg-check.js","pre-commit","import","require","err_require_esm"]],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}}]
---
# commit-msg-lang.js / commit-msg-check.js / .githooks/commit-msg — the published … (2/2)
⚠️ **WHAT IS DELIBERATELY LET THROUGH, and each exclusion protects a real gesture**: a message too short to decide (indecidable, never guessed) · the subjects git writes itself (`Merge …`, `Revert "…"`, `fixup!`) · the trailer block, recognised as the LAST paragraph only — shape alone would swallow a conventional-commit subject (`fix: …`) and the gate would judge almost nothing · git's own comments (they are LOCALISED) · the `git commit -v` diff, cut at the scissors line.
⚠️ **FAIL-CLOSED AND LOUD in `tools/commit-msg-check.js`** (an unexpected error refuses and prints the cause), but **FAIL-OPEN without `node_modules`** in the hook: breaking the first commit of whoever clones the repo is how a hook gets uninstalled. Bypass = `git commit --no-verify`, legitimate and CONSCIOUS, never automated.
⚠️ **NEVER PIPE the checker inside the hook** (`| tail`, `| grep`): in sh the exit code is the LAST link's, so a refusal would read as success — same trap as `.githooks/pre-commit`. 🛑 Never add a test suite to it either: measured ~1.7 s, and the day it costs 10 s it gets uninstalled.
⚠️ **`eld` IS ESM-ONLY** (its package exports only an `import` condition) hence the dynamic `import()` in the shell — a `require` throws `ERR_REQUIRE_ESM`, i.e. a gate that always crashes.
