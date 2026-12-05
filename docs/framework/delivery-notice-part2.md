---
rules: [{"pattern":"delivery-notice-pure","scope":["ctxroute"]},{"pattern":"http-lane-differential.test.js","scope":["ctxroute"]},{"pattern":"delivery-notice-integration.test.js","scope":["ctxroute"]}]
mode: "smart"
threshold: 33
---
# delivery-notice-pure.js — telling the human whether an invocation finished (2/4)
⚠️ The two wordings are FROZEN, asserted verbatim by the test suites: `ctxroute: all N chunk(s) delivered — M of K declared frames reached the daemon` and `ctxroute: N chunk(s) deferred to the next action`. Names a COUNT, never a CAUSE — same law as the withholding notice.
🔴 **THE "INCOMPLETE" TRIGGER SHIPPED AND WAS REVERTED THE SAME HOUR — 31 FALSE ALARMS OUT OF 32,
MEASURED ON THE REAL DAEMON.** It rested on *"a NEW invocation of the same agent PROVES the prior one
is closed — an agent never runs two tool calls at once"*. **That premise is FALSE**: Claude Code issues
tool calls IN PARALLEL (its own documentation, and the harness reminds every agent of it each turn), so
two live invocations of one agent interleave and every frame of B declares A closed while A is still in
flight. Two interleaved 32-frame calls produced the whole ladder of alarms while EVERY frame had arrived.
🛑 **AN ALARM THAT CRIES ON HEALTHY TRAFFIC IS WORSE THAN NO ALARM** — it becomes wallpaper, and the day
