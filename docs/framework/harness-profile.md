---
match: [harness-profile.js, harness-profile-gate.test.js]
scope: [ctxroute]
mode: smart
rank: 512
---
# harness-profile.js — THE HARNESS DIALECT, IN ONE SINGLE PLACE (㊽, 2026-08-14) (1/5)
🛑 **It is DATA, not code**: zero logic, zero I/O, zero dependency. **Porting a harness = editing THIS file, NEVER the engine.** Default values derived from the DOCUMENTED hook contracts (doc-first), not from a local corpus.
🔴 **BORN OF AN INVARIANT ASSERTED BUT NEVER GUARDED.** The porting contract says "ABSOLUTELY FORBIDDEN to modify `sources/`", and `sources-must-not-know-the-harness` was supposed to hold it — **but it only looks at IMPORTS, never at a LITERAL**. Measured: `sources/file.js` carried `'Bash'`, `apply_patch`, `file_path`, `remotePath` hard-coded, and `apply_patch` is a **CODEX** name ⇒ the leak had ALREADY happened, without a test flinching. **An invariant no machine checks is not an invariant.**
⚠️ **WHAT WE DETECT INSTEAD OF LISTING — the SHELL.** No list of shell tools: we look at the **presence of a `command` parameter**. **MEASURED over 7,553 real calls**: 4 tools carry one (`Bash`, `PowerShell`, `mcp__ssh__ssh_exec`, `mcp__infra__infra_call`), **all 4 are shells, zero exceptions**. Testing by NAME made **809 commands out of 4,396 (18 %) INVISIBLE** to the trigger — all PowerShell, all SSH. 🛑 Adding a `shellTools` to the profile makes the gate go RED: a list is born stale and fails SILENTLY.
More of this doc arrives when a gesture names its subject: `harness-profile-part2.md` to `harness-profile-part5.md`.
