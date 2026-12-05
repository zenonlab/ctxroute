---
mode: "smart"
rules: [{"pattern":"docfacts.js","scope":["faits"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"docfacts.test.js","scope":["faits"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"docfacts.property.test.js","scope":["faits"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"language-doc.js","scope":["faits"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"language-doc-gate.test.js","scope":["faits"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}}]
---
# docfacts — a doc can no longer ASSERT what the code contradicts (2026-08-14) (2/2)
- ⚠️ **NON-NEGOTIABLE ANTI-DORMANCY**: empty `faits` ⇒ FAILURE. A broken deriver would make the gate green by analyzing NOTHING (already paid 3× here: deps-purete, deadline-gate, couches-gate).
- ⚠️ **Part ③ of the gate = COMPLETENESS**: every word of the real vocabulary must be READABLE in the doc. Without it, a block EMPTY on both sides would be "conformant" — the amputation would pass again.
- ⚠️ **Part ⑥ = anti-copy**: a generated fact must NOT be restated in prose elsewhere, otherwise the copy re-drifts and nobody sees it.
- ⚠️ Negative-check **IN MEMORY**, never on the real file (a disk sabotage brought down 38 tests on 2026-08-03).
- 🛑 **The `yaml` examples of `LANGUAGE.md` are judged by the REAL validator** (2026-12-03, `language-doc-gate`): an example the engine refuses teaches the adopter a rejected doc. At least four blocks (one per question), and a refused witness reddens in memory.
