---
match: ["scope-reach.js", "scope-reach.test.js", "scope-reach-pure.js", "scope-reach-pure.test.js"]
mode: smart
threshold: 32
---
# scope-reach.js — the instrument that settles "would widening `scope` cost anything?" (1/3)
- 🔑 **BORN OF WORK ITEM 59**: the decision lived on a measurement, the measurement lived in a throwaway script, and the backlog promised it was "reproducible in 3 minutes". **A decision whose evidence cannot be replayed is a decision nobody can revisit.**
- 🛑 **THE TOOL NAMES ARE DERIVED, ANCHORED ON `"type":"tool_use"`.** Two earlier versions were both wrong: a HAND-WRITTEN list (defect ㊽, inside the tool meant to expose it — right answer BY LUCK, which is worse) and a match on every `"name":` field (**343** false collisions against 1 real, because SKILL and AGENT names share the key). Never loosen the anchor.
- ⚠️ **TRI-STATE EVERYWHERE**: no corpus, or files read with zero tool call extracted, ⇒ **NOT MEASURED**, exit 2. A `0` would read as "nothing collides" — false good news. **Two DISTINCT messages, never merged**: "no corpus at X" sends the reader to a missing directory, "corpus at X yielded no tool call" says the transcript SHAPE changed.
- ⚠️ **BOTH ROOTS COME FROM `paths.js`, NEITHER IS REBUILT HERE** (21/08/2026): the doc corpus from `paths.fileDocsDir()`, the transcripts from `paths.transcriptsDir()`. Measured against a folder other than the one the harness writes or the engine reads, the measurement answers about nothing — and this tool exists precisely so a decision can be REPLAYED. 🛑 This line named only the doc corpus on 21/08 while the transcript root was STILL assembled here from `os.homedir()`, with no env var at all: the same defect the fleet root had in three scripts, on a different second segment. Judged now by `fleet-hooks-path.test.js` (cell ③ + the spawn cell ⑪, override `CTXROUTE_TRANSCRIPTS_DIR`).
More of this doc arrives when a gesture names its subject: `scope-reach-part2.md` to `scope-reach-part3.md`.
