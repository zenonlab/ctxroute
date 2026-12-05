---
mode: "smart"
threshold: 30
rules: [{"pattern":"split-scope-pure.js","scope":["http-lane.md","split","pretool-core","signature"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"split-scope.test.js","scope":["http-lane.md","split","pretool-core","signature"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}}]
---
# split-scope-pure.js — an action is SPLIT once, never once per frame (3/6)
connections on a server that is perfectly alive (`http-lane.md`). Same reasoning, same measured
effect, as the two floors below.
🛑 **SI you add a caller of `split`, you MUST key it on the INPUTS and never on the invocation.**
`pretool-core` has THREE: the deciding frame, the replay of frames 2..N, and the CARRYOVER — which
splits the plan of a **DIFFERENT** invocation. An invocation key would file one action's frames under
another's name, and the failure is silent and wrong CONTENT. Keyed on what the function is a
function of, a wrong guess can only ever MISS, i.e. recompute, i.e. yesterday's behaviour.
🛑 **SI you touch `signature`, everything the split depends on MUST still reach the hasher** — the
