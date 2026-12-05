---
rules: [{"pattern":"FILE-MAP.md","scope":["ctxroute"]},{"pattern":"REFACTOR-PLAN.md","scope":["ctxroute"]},{"pattern":"REFACTOR-ARCHIVE.md","scope":["ctxroute"]},{"pattern":"steering-single-copy.test.js","scope":["ctxroute"]}]
mode: "smart"
threshold: 91
---
# FILE-MAP.md / REFACTOR-PLAN.md — the repo's 2 STEERING documents (5/8)
🛑 It still does not prove a work item lives in the CODE: that stays undecidable, same honesty as parts ①-④.
⚠️ **PART ④ (2026-08-12): every numbered OPEN work item MUST appear in the "WHAT REMAINS OPEN" table.** 🔴 Born of an omission that cost a WHOLE SESSION: ㊴ and ㊵ (the 2 priorities, written the day before) were not there ⇒ an agent read the head, concluded "only comfort work remains", and worked on something else. 🛑 **The table declares itself a "COMPLETE list": it must therefore be one, mechanically.** Scope = NUMBERED sections (measured: 2 numbered / 3 narrative ⇒ 0 false positives); it does not prove that a work item still lives in the code (undecidable), only that it is REACHABLE from the head.
⚠️ **PART ③ (㉜, 2026-08-08): if you WRITE the head, it must cite the commits it does not yet name.** ② compared two figures both coming from the head itself ⇒ GREEN on a head that counts right and forgets 9 commits (measured). 🛑 The "commits OF THE DAY" rule is DISCARDED on measurement: a NIGHT session crosses midnight, "the day" is not decidable. Silent if the head is untouched (otherwise it would require rewriting it at every commit) and on shallow clones (CI has no history).
