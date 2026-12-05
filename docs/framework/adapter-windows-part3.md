---
mode: "smart"
threshold: 57
rules: [{"pattern":"reconcile-adapter-windows.ps1","scope":["service-units-gate","require","eaddrinuse","paths.httpendpoint"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"ctxroute-adapter.task.xml","scope":["service-units-gate","require","eaddrinuse","paths.httpendpoint"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}},{"pattern":"declare-http-address.js","scope":["service-units-gate","require","eaddrinuse","paths.httpendpoint"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}}]
---
# service/ — the Windows dedicated adapter (WINDOWS ONLY, 2026-09-03) (3/7)
🛑 **NEVER SPELL A LONG COMMAND-LINE OPTION INSIDE THE TASK XML COMMENTS.** XML forbids a double hyphen anywhere in a comment and a real parser rejects the WHOLE file — measured on the installer's very first real run. `service-units-gate` catches it, derived from the directory.
🛑 **NEVER READ A VALUE BY REQUIRING A SHELL.** The installer read the port with `require(http-daemon.js)`, a module that STARTS a daemon when loaded: the read bound a second instance, hit `EADDRINUSE` and exited 1 — on the RE-install path only, which is the one anyone exercises twice. Values come from `paths.httpEndpoint()`, which resolves and starts nothing.
