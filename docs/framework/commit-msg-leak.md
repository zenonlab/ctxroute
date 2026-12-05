---
rules: [{"pattern":"commit-msg-leak.js","scope":["ctxroute"]},{"pattern":"commit-msg-leak.test.js","scope":["ctxroute"]}]
mode: smart
threshold: 25
---
# commit-msg-leak.js — the published MESSAGE is scanned too (2026-08-27) (1/5)
🔴 **BORN OF A HOLE NOBODY GUARDED**: `.githooks/pre-commit` scans TRACKED FILES, `commit-msg`
checked ENGLISH only. Between the two, the message TEXT was read by no anti-leak gate at all — and
`git log` is the first surface a fork reads, forever.
🛑 **THE TRAILER BLOCK IS EXCLUDED, and that is not a convenience.** `Co-Authored-By:` carries an
address BY DEFINITION, so scanning the whole message refuses the repository's most ordinary commit.
Measured the day it shipped: **it blocked its own delivery commit.** The reader is REUSED from
`commit-msg-lang.js` (`bodyLines` + `trailerBlockStart`) — two definitions of "trailer" would
diverge in silence. Sealed by a founding cell, seen red by removing the exclusion, with a CONTROL
More of this doc arrives when a gesture names its subject: `commit-msg-leak-part2.md` to `commit-msg-leak-part5.md`.
