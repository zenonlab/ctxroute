---
rules: [{"pattern":"git-env-door-gate.test.js","scope":["ctxroute"]},{"pattern":"ps1-bom-gate.test.js","scope":["ctxroute"]}]
mode: smart
threshold: 30
---
# git-env-door-gate / ps1-bom-gate — INHERITED ENV and FILE ENCODING (2026-08-21) (1/3)
🔴 **`GIT_*` IS EXPORTED BY GIT TO ITS HOOKS, INHERITED BY EVERY CHILD, AND IT BEATS `cwd`.** MEASURED: a `git add` aimed at a sandbox in the OS tmpdir staged its trap file into the REAL index, the file reached a commit, and three `--amend` in a row could not remove it — each commit re-ran the hook, which re-ran the test, which re-staged the file.
🛑 **ONE DOOR PER FILE, AND IT SCRUBS THE WHOLE FAMILY.** Scrubbing a single call site was measured INSUFFICIENT (two other cells of the same suite still failed under a poisoned env), and "unset the right variable" is unwritable: nobody can enumerate what a future git version exports.
⚠️ **DETECTION IS AST (`ast-grep`), NEVER REGEX** — a `git` spawn quoted in a comment or a string is a MENTION. The spawn PRIMITIVES are DERIVED from what the repo imports from `node:child_process`: a hand list is born stale, and that textual derivation reads the destructuring braces with `[^{}]*`. 🔴 **"A name read from a comment only ADDS a harmless pattern" was FALSE — measured 2026-09-30**: a lone `{` in a comment above a `require` made the old `[^}]*` swallow the comment, its capitalised words (`NOT`, `IS`, `A`…) became primitives, the generated rule broke and the scan saw ZERO call sites. The anti-vacuity floors caught it (that is what they are for); a cell now holds the real shape.
⚠️ **FAIL-CLOSED ON THE PROOF**: an `env:` whose binding is not seen deleting `GIT_*` keys counts as UNSCRUBBED. Proving it harder would mean EXECUTING the file, and a static gate that runs the code it judges is no longer static.
More of this doc arrives when a gesture names its subject: `env-and-encoding-gates-part2.md` to `env-and-encoding-gates-part3.md`.
