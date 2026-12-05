---
rules: [{"pattern":"delivery-notice-pure","scope":[["ctxroute"],["tool_use_id","http-server.js","messagefor","answer.systemmessage","permissiondecision"]],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"http-lane-differential.test.js","scope":[["ctxroute"],["tool_use_id","http-server.js","messagefor","answer.systemmessage","permissiondecision"]],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"delivery-notice-integration.test.js","scope":[["ctxroute"],["tool_use_id","http-server.js","messagefor","answer.systemmessage","permissiondecision"]],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}}]
mode: "smart"
threshold: 33
---
# delivery-notice-pure.js — telling the human whether an invocation finished (4/4)
`tool_use_id`, so interleaved invocations never share a counter — two parallel 32-frame calls each got
their full delivery and the completion notice fired once per call, correctly.
🛑 A notice never decides: `http-server.js` only appends `messageFor()`'s text to `answer.systemMessage`, joined with ' · ', and never touches `permissionDecision`.
