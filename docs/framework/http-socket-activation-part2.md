---
mode: "smart"
threshold: 30
rules: [{"pattern":"http-socket-activation.test.js","scope":["sockets","launch_activate_socket","launch|activate_socket|listen_fds","http-lane-reference.md"],"keys":{"scope":["file_path","path","cwd","command","content","new_string","old_string","body","input","patch"]}}]
---
# http-socket-activation.test.js — the OS owns the socket, so a death costs nothin… (2/2)
🔴 **LINUX ONLY, AND THE OTHER TWO ARE DECLARED, NEVER SIMULATED.** macOS HAS the capability (`Sockets` in the plist) but retrieval goes through `launch_activate_socket`, a C function of XPC — **MEASURED on Node 22.15.1: the 54 builtin modules expose NOTHING matching `/launch|activate_socket|listen_fds/`**, so it is unreachable in pure JS and a native addon is refused. Windows has no equivalent, and Node settles it anyway: *"Listening on a file descriptor is not supported on Windows"* (net, v22). **Both keep the eager restart AND the silent window** — say that, never imply parity.
📚 History and eliminated hypotheses: `http-lane-reference.md` (`inject: never`).
