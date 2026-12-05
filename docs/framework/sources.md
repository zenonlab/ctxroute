---
rules: [{"pattern":"sources/","scope":["ctxroute"],"rank":536},{"pattern":"frontmatter.js","scope":["ctxroute"],"rank":537},{"pattern":"frontmatter.property.test.js","scope":["ctxroute"],"rank":538},{"pattern":"sources-file.property.test.js","scope":["ctxroute"],"rank":539},{"pattern":"file-differential.test.js","scope":["ctxroute"],"rank":540},{"pattern":"sources-file.test.js","scope":["ctxroute"],"rank":551},{"pattern":"sources-mcp.test.js","scope":["ctxroute"]},{"pattern":"sources-tool.test.js","scope":["ctxroute"]},{"pattern":"mcp-differential.test.js","scope":["ctxroute"]},{"pattern":"frontmatter.test.js","scope":["ctxroute"],"rank":552}]
mode: smart
threshold: 168
rank: 536
---
# sources/*.js + frontmatter.js — unified engine (✅ LIVE, merge COMPLETED 2026-07-17) (1/15)
⚠️ IN PROD: the single gate `doc-inject.js` (matcher `*`) consumes sources/file.js (file) AND sources/mcp.js (MCP). History/decisions: `REFACTOR-PLAN.md` (status COMPLETED). Breaking a source = no more doc injected for the whole agent fleet.
⚠️ PURE (gates `sources-must-stay-pure` / `frontmatter-must-stay-pure`): zero fs/path/process. This is the CONDITION for mutating without equivalent mutants, not a testing comfort.
⚠️ NO HARNESS DIALECT (gate `sources-must-not-know-the-harness`): a source answers "which docs?", it decides NOTHING. `permissionDecision`/`hookSpecificOutput` = the GATE's job. That is what makes the Codex port trivial (write a gate, not an engine).
⚠️ `sources/file.js` = heir of `protect-files.js` (`cd &&` reconstruction, Codex `apply_patch` — patch in `input`/`patch`/`command`, `command` = REAL Codex shape ≥ 0.144 measured 2026-07-19 —, scope over ALL params, `norm()` backslash+case). Any "improvement" without rerunning the differential = silent regression over 532 rules nobody reviews.
More of this doc arrives when a gesture names its subject: `sources-part2.md` to `sources-part15.md`.
