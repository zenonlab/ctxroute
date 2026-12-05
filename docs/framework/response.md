---
rules: [{"pattern":"response-pure","scope":["ctxroute"]},{"pattern":"response-wiring","scope":["ctxroute"]},{"pattern":"http-response-moment","scope":["ctxroute"]}]
mode: smart
---
# `response` — a doc decided AFTER the tool answered (2026-09-23) (1/3)
🛑 **OFF BY DEFAULT, NOT RECOMMENDED ON CLAUDE CODE (operator decision, 2026-09-23).** `afterFrames` absent or `0` = the moment does not exist. Measured the hour it went live: 2 extra POSTs per tool call (~20-30 ms), a "2 of 2 delivered" line under every tool, for a capacity no doc used. If you turn it on, you MUST first write the doc that needs it and measure the refusal rate before and after. Codex (command lane, no frames) keeps it.
🔑 **Every other word reads what the agent SENT; `response: {"scope": [...], "exclude": [...]}` reads what the tool ANSWERED.** A SETTING in `frontmatter.settingRegistry()` (not a per-rule operator: the answer belongs to the ACTION), resolved by gate.js like `category` (entry > `defaults.{source}` > framework `null`, NO global stage). Accepted in file docs, `tool` docs, MCP docs, skills and `defaults`; refused inside a `rules` entry and in `docs/session/`.
🛑 **A WORD OF THE LANGUAGE, NEVER A KEY OF THE DATA.** Reaching the answer through `keys` was proposed and REJECTED (operator): a parameter named `response` would have collided with it. A reserved sigil (`@response`) was rejected too: it makes the collision rare, never impossible. The STRUCTURE separates them.
More of this doc arrives when a gesture names its subject: `response-part2.md` to `response-part3.md`.
