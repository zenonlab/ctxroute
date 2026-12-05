---
rules: [{"pattern":"skill.js","scope":["ctxroute"]},{"pattern":"sources-skill.test.js","scope":["ctxroute"]},{"pattern":"skill-registry-gate","scope":["ctxroute"]}]
mode: smart
threshold: 53
---
# sources/skill.js — the "skill" SOURCE: triggers a skill by PERIMETER (0 duplication) (1/5)
⚠️ PURE, mutated 100%. REUSES `matchingDocs` (FILE dimension: `match`/`scope`/`exclude` OR per-entry `rules` since 07-19 — SAME vocabulary as the docs, `perimeter` removed 07-18, a synonym = duplication; `rules` exclusive with match/scope/exclude, `not` schema + runtime precedence, validation delegated to matchingDocs — zero duplicated guard) + `lib.serverName`/`toolSuffix`/`getByPath` (MCP dimension, 3 GRAINS: `"srv"` · `"srv/tool"` · `"srv/sub-tool"` via subToolParam) — NEVER a 2nd matcher. Both dimensions in a UNION deduped per doc.
⚠️ Injects the SKILL BODY read LIVE (`paths.skillsDir()`, harness frontmatter stripped) — maintainer decision 2026-07-18: MECHANICAL injection guaranteed, never "hoping the agent obeys". Zero duplication: the skill file = the only truth, read at every injection. Pointer fallback ONLY if the file is unreadable. The read lives in the ADAPTER (source-adapters), the source stays PURE.
⚠️ CADENCE (2026-08-04): `declFor(entry)` SETS the entry and resolves NOTHING — invalid value = key OMITTED. The whole cascade (`defaults.skill` > global > framework `once`) lives in gate.js, SINGLE POINT. ⚠️ `skillDefaults` REMOVED (generalized into `defaults.skill`), and `declFor` no longer takes a 2nd argument: giving it back would resurrect the DOUBLE cascade (two resolutions that diverge in silence) — a case in sources-skill.test.js turns red if it comes back. ⚠️ DELIBERATE ASYMMETRY: a skill SKIPS the global stage (default `once`, docs `smart`) — unifying would flip ALL skills at the first global config set.
More of this doc arrives when a gesture names its subject: `skill-source-part2.md` to `skill-source-part5.md`.
