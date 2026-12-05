---
mode: "smart"
threshold: 30
rules: [{"pattern":"ctxroute","exclude":["explain.js","ctxroute/docs/","ctxroute-config.json","NOSKILL"],"scope":["driftunit"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"],"match":["-command","-commandPaths"]}}]
---
# ctxroute-skill-rest (9/29)
6. **Default behavior = the PREVIOUS behavior, identical** — differentials stay green with no edit.
7. **UNIVERSALITY OF SIGNALS**: base matching ONLY on what EVERY harness exposes BY NECESSITY (paths, commands, MCP tool names). Never an optional harness metadata as the sole trigger — an optional signal is a perimeter that dies silently on a harness that omits it. `cwd` is the counter-example, proven universal by doc-first measurement (a common field of both harnesses' hook contracts) — the lesson is "measure universality before refusing", not "cwd is forbidden".
8. **THE KNOB TEST**: "can the existing data (patterns/scope/exclude) already express the distinction?" YES ⇒ nothing to add (precedent: `cwd` became a plain matchable param, no new word). NO ⇒ one vocabulary word, full 4-authority cascade (precedent: `driftUnit`). Measure the real case FIRST, never preventively.
