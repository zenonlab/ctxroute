---
mode: "smart"
threshold: 30
rules: [{"pattern":"ctxroute","exclude":["explain.js","ctxroute/docs/","ctxroute-config.json","NOSKILL"],"scope":["deadline.arm","paths.js","stdout-exit.js","printthenexit","exitunlessprinting","process.exit","service","stdout-exit-gate.test.js"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"],"match":["-command","-commandPaths"]}}]
---
# ctxroute-skill-rest (14/29)
3. **Every shell**: arms `deadline.arm()` before any I/O, fully fail-open (error = silent exit 0), paths via `paths.js` only, decisions via the pure modules only, and PRINTS only through `src/stdout-exit.js` (`printThenExit`; `exitUnlessPrinting` on a path that may have printed) — `process.exit` cuts stdout AND stderr at 64 KB on a POSIX pipe (measured 2026-10-01, invisible on Windows). Same law for EVERY entry point of `src/`/`tools/`/`service/`: a file that writes a stream leaves with `return exitAfterFlush(code)` or `process.exitCode = code; return;`, never `process.exit` (gate `stdout-exit-gate.test.js`, rule ②).
4. **MANDATORY proofs before wiring**: integration suite by real spawn on a tmpdir corpus + doctor extension (a probe per new gate + wiring check + a negative-check that SABOTAGES a copy and demands the scream).
5. A harness WITHOUT an event = skip that path and note it, never a bodged workaround.
6. Done = `npm test` green + mutation green + doctor green on the real wiring + journal/skill updated.
