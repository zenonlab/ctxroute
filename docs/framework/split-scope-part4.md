---
match: ["split-scope-pure.js","split-scope.test.js"]
mode: "smart"
threshold: 30
---
# split-scope-pure.js — an action is SPLIT once, never once per frame (4/6)
frame count, the budget, the segment count, then each id and each text. Anything left out is a fact
two different emissions may disagree on while sharing an answer, i.e. one action served the other
one's frames. The encoding is **LENGTH-PREFIXED**, so it is self-delimiting: concatenating id and
text makes `{a, bc}` and `{ab, c}` hash alike, and a separator CHARACTER would only be as safe as
the assumption that no document contains it. A count cannot be forged.
🛑 **AND THE FUNCTION IS MADE TOTAL BY ONE MECHANISM, NEVER TWO.** The first version guarded the
hasher's shape AND wrapped it in a catch that answered the same: **17 mutants survived, every one
equivalent by construction**. A test written for an absorbed guard freezes dead code for ever — the
