---
rules: [{"pattern":"delivery-notice-pure","scope":[["ctxroute"],["frame-sequencer-pure"]],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"http-lane-differential.test.js","scope":[["ctxroute"],["frame-sequencer-pure"]],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"delivery-notice-integration.test.js","scope":[["ctxroute"],["frame-sequencer-pure"]],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}}]
mode: "smart"
threshold: 33
---
# delivery-notice-pure.js — telling the human whether an invocation finished (3/4)
it is right nobody reads it. Reverted WHOLE rather than patched: tracking N in-flight invocations per
scope would STILL need to know when one ENDS, and **the harness never says a tool call is over**. Same
hole, more code.
⚠️ **WHAT WOULD BE NEEDED, and it does not exist today**: a fact that CLOSES an invocation. Until one is
found, an incomplete delivery is reported only at LRU eviction — in practice never. 🛑 **Do NOT rebuild
this trigger on a new premise about agent behaviour**: MEASURE the premise first, with two interleaved
calls, which is exactly what nobody did.
⚠️ **WHAT DOES HOLD UNDER PARALLELISM, verified the same hour**: `frame-sequencer-pure` keys its table by
