---
rules: [{"pattern":"scale-bench.test.js","scope":[["ctxroute"],["evict_levels","bar_evict"]],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}}]
mode: "smart"
threshold: 186
---
# scale-bench.test.js: the SLOPE at the real sizing, never a millisecond (2/20)
🔴 **THREE AXES, AND THEY ANSWER DIFFERENT QUESTIONS — never quote one for another.** **A = HELD STATE** (cells ①②, scopes 384→3072): does holding more agents' memory cost more per request? **B = CONNECTED AT ONCE** (cells ③④, 64→1024 established clients, held state FROZEN at 128 scopes): does serving ONE agent cost more because N others exist? **D = CONTENTION** (cells ⑤⑥, 4→32 writers on ONE lock, 2026-08-23): what does one critical section cost when the 32 frames of a single action dispute the same lock? **A map with 1024 entries is neither 1024 concurrent clients nor 32 writers inside one critical section.** ⚠️ `EVICT_LEVELS`/`BAR_EVICT` (axis C, eviction) are DECLARED in the file with NO cells behind them: constants, never a measurement — do not quote them.
🔴 **MARGIN A = 1.67, DERIVED FROM THE MEASURED PAIR** HEALTHY 0.89 · SABOTAGED 3.13 ⇒ √(0.89×3.13). It was 3.0 and the sabotaged store cleared it by 4 % — the gate CERTIFIED a defect. **RE-DERIVED 2026-08-25 on the redefined quantity and it came back to the SAME number**: healthy 0.83/0.91 · sabotaged 3.10/3.30 ⇒ √(0.91×3.10) = 1.68. Nothing was tuned to fit.
