---
mode: "smart"
threshold: 41
rules: [{"pattern":"badge-label-pure.js","scope":[["ctxroute"],["emitted","ctx.emitted","pretool-differential","gate.doclabel","chunkpart","includes","budget.baseid","doc#2","doc#3"]],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"badge-label.test.js","scope":[["ctxroute"],["emitted","ctx.emitted","pretool-differential","gate.doclabel","chunkpart","includes","budget.baseid","doc#2","doc#3"]],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}}]
---
# badge-label-pure.js — WHICH NAME the "📄 doc: …" badge announces (3/4)
⚠️ **ASKED PER DOCUMENT, never per frame** — a frame carries a whole document beside another one's pieces, and each is named by its own rule. Mutation proved this is where the blind spot sits: with a single document in `emitted`, "is THIS one chunked?" weakens to "is ANYTHING chunked?" and four mutants survive. ⚠️ `ctx.emitted` absent ⇒ historical path, so any consumer may ignore the key.
🛑 **IF YOU TOUCH THAT BRANCH YOU MUST KEEP THE WHOLE-DOCUMENT PATH BYTE-IDENTICAL** — it is the protect-files parity sealed by `pretool-differential`, and the frozen oracle NEVER chunks, which is exactly why the fix lives here and never in `gate.docLabel`.
🛑 **IF YOU TEST WHETHER AN ID IS A PIECE, USE `chunkPart` — NEVER `includes('#')`**: a document whose own name carries a `#` would be mistaken for a piece. `chunkPart` reads the LAST `#`, so a re-chunked piece (`doc#1/2#2/4`) is recognised too.
⚠️ **A MULTI-DOCUMENT FRAME NAMES THEM ALL**, deduplicated by `budget.baseId` (else `doc#2` and `doc#3` cite the same name twice), 3 max then `+N` — a badge is a STATUS LINE, not a table of contents. Empty result ⇒ the caller DROPS the badge: an orphan "(chunk 3/7)" that never says OF WHAT worries more than silence.
🔴 **A CONTROL WHOSE TAG AND LABEL AGREE CANNOT SEE WHICH ONE WAS READ** — mutation proved it (`if (chunkPart(...))` → `if (true)` survived six cells). ⇒ any new cell here MUST make them DISAGREE, or it certifies whichever path it finds.
