---
rules: [{"pattern":"wiring.json","scope":["ctxroute"]},{"pattern":"wiring-plan.js","scope":["ctxroute"]},{"pattern":"wiring-generate.js","scope":["ctxroute"]},{"pattern":"wiring-plan.test.js","scope":["ctxroute"]},{"pattern":"wiring-drift-gate.test.js","scope":["ctxroute"]},{"pattern":"wiring-plan-splice.test.js","scope":["ctxroute"]},{"pattern":"wiring-dialect.js","scope":["ctxroute"]},{"pattern":"wiring-dialect.test.js","scope":["ctxroute"]},{"pattern":"wiring-harness-portability.test.js","scope":["ctxroute"]},{"pattern":"wiring-fictional.json","scope":["ctxroute"]}]
mode: "smart"
threshold: 147
---
# wiring.json / wiring-plan.js / wiring-dialect.js / wiring-generate.js — ONE MANI… (8/15)
🛑 **IT DOES NOT REPLACE `doctor.js --settings` — the two are DEFENCE IN DEPTH.** This gate PREVENTS (the live wiring is exactly what the manifest generates, so a hand edit is red before it is executed); the doctor CATCHES (coordinates, lane coherence and dead paths on whatever is really there, including declarations the manifest does not own, at session start on a machine no test reaches). Deleting either leaves a whole failure mode uncovered.
