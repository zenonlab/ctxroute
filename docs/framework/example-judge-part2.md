---
mode: "smart"
threshold: 30
rules: [{"pattern":"undocumented-changes.js","scope":["env_without_git","git_*","git_dir","git-env-door-gate","touched","max_findings"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}}]
---
# examples/judges/undocumented-changes.js — the EXAMPLE judge of `wrapUp` (2/2)
🛑 **EVERY `git` CHILD GETS `ENV_WITHOUT_GIT`** (the `GIT_*` family dropped, the ceiling kept: it only stops the search): run from inside a git hook, an inherited `GIT_DIR` beats `cwd` and git reads ANOTHER repository. IF you add a git call, pass that env — `git-env-door-gate` reddens otherwise.
⚠️ A file written by a SHELL command is not in `touched` (the harness does not report it): say so to adopters, never guess it.
⚠️ Findings are bounded (`MAX_FINDINGS` 50) and the rest is COUNTED in one more finding, never dropped. Outside a git repository it passes with a stderr note: a judge the agent can never satisfy only burns the nudges.
