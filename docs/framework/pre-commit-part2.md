---
mode: "smart"
threshold: 30
rank: 567
rules: [{"pattern":"pre-commit","scope":[["ctxroute"],["prepare","100755","--no-verify"]],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}}]
---
# .githooks/pre-commit — one of the TWO BLOCKING gates in the repo (2/2)
⚠️ **FAIL-OPEN without `node_modules`** (fresh clone): it lets things through WHILE SAYING SO. A hook that breaks the 1st commit of whoever clones the repo is a hook that gets uninstalled — and an uninstalled gate protects zero.
⚠️ **Installed by the `prepare` script** (`core.hooksPath .githooks`): an unversioned hook does not survive a clone. Mode **`100755` in the git INDEX** (Windows has no execute bit — check it with `git ls-files -s`, never on disk).
⚠️ `--no-verify` remains LEGITIMATE in an emergency, but must stay a CONSCIOUS action: never automate it (lesson ㉝ — a rule bypassed by default is worse than no rule).
