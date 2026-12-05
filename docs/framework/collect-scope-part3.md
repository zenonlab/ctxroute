---
mode: "smart"
threshold: 30
rules: [{"pattern":"collect-scope-pure.js","scope":["corpus.js"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"collect-scope.test.js","scope":["corpus.js"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}}]
---
# collect-scope-pure.js — the corpus is COLLECTED once per ACTION, never per frame (3/4)
🛑 **THIS IS NOT A CORPUS CACHE, and the distinction is load-bearing.** `corpus.js` owns residency
and its KERNEL invalidation; nothing here second-guesses that layer. This table remembers only that
ONE ACTION already built its accumulator, and the record dies with the entry. A doc edited between
two actions is picked up by the next action's first frame, exactly as before.
⚠️ **THE WINDOW IS DECLARED, NEVER HIDDEN**: a doc edited between frame 1 and frame N of the SAME
action is served as it was at frame 1. Bounded by one tool call — the SAME residual its twin
declares for the code, and the price of delivering ONE coherent action instead of 32 differently
dated halves.
