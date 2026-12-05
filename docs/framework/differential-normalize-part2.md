---
mode: "smart"
threshold: 34
rules: [{"pattern":"differential-normalize","scope":["mcp-differential","--frame","withoutordinal"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}}]
---
# differential-normalize.js — the reader that could make the differentials BLIND (2/3)
🛑 **NEVER BY ARRIVAL ORDER**: no harness guarantees it (hooks run in parallel, aggregation unspecified). Frames are read by their NUMBER, the total and the end marker must agree across them, and a chunk missing, duplicated or out of order is a LOUD refusal.
🛑 **FAIL-CLOSED, ZERO FALLBACK**: `{ok:false, reason}` on an unparsable envelope · a frame from another emission · a lone-frame seal inside a multi-frame delivery · a continuation sitting mid-frame · a delivery that still DEFERS. The caller MUST stay RED — never fall back to a weaker comparison. Cell ② (a sabotage in the LAST chunk) is the one that proves the gap is closed and not merely renamed.
✅ **BOTH NETS NOW DRIVE THE FRAMES (2026-08-22) — the asymmetry lasted one day and it is the class this repo keeps paying for.** `mcp-differential` still spawned ONCE, passed no `--frame` and applied `withoutOrdinal` alone; measured harmless (its tmpdir fixtures peaked at 233 c against a 7,681 c frame, so nothing was ever chunked) and harmless BY LUCK OF SIZE — the same countdown the twin was on. 🛑 **TWO CALLERS OF ONE READER MUST NOT READ THE TRANSPORT TWO WAYS**, or the module is a single source in name only. ⚠️ Driving alone proves NOTHING: a net reassembling one frame every time is the old comparison renamed ⇒ each net owes a MULTI-FRAME cell whose frame count is ASSERTED, so a widened frame reddens it instead of silently making it single-frame again.
