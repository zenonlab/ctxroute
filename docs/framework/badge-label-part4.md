---
match: ["badge-label-pure.js","badge-label.test.js"]
scope: ["ctxroute"]
mode: "smart"
threshold: 41
---
# badge-label-pure.js — WHICH NAME the "📄 doc: …" badge announces (4/4)
⚠️ **TWO EQUIVALENT MUTANTS WERE REMOVED AT THE SOURCE, never tested** (2026-09-13): a `bases[0] !== undefined ? … : injected[0]` ternary whose branches cannot differ, and an `if (names.length === 0) return ''` guard the expression below already absorbs. 🛑 Writing a test for absorbed code freezes it for ever — re-adding either is re-adding a survivor.
