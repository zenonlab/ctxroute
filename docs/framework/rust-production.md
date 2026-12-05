---
match: ["ctxroute-release", "ctxroute.exe", "ctxroute-rs"]
mode: once
---
# Production is the Rust binary (2026-11-27)
- 🛑 Production = `Desktop/ctxroute-release/bin/ctxroute.exe`, built from `Desktop/ctxroute-rs` (release profile). The `ctxroute-http` task and the 12 `command` hooks of `settings.json` start it; the HTTP frames and the `/mod` lane reach its daemon. Node no longer runs.
- 🛑 NODE IS FROZEN (operator decision, 2026-12-03, « abandonne Node »): a NEW behaviour is written in `ctxroute-rs` ONLY, with its own Rust judges; this repository no longer receives engine code. It stays the oracle of what it already does (last behaviour: `7502d00`, the pressure tiers), so the Rust differentials stay green on that. Reason measured: every word cost four writings (Node engine, Node model, tests, Rust).
- Delivering a build: rename the running `bin/ctxroute.exe` aside (Windows locks a running executable, a rename is allowed), copy the new one in. The daemon sees its own file change, exits 90 and the task restarts it. Delete the renamed copies once no process holds them.
- Rewiring: `CTXROUTE_REPO_DIR=<this repo> bin/ctxroute.exe wiring wiring-generate --settings <file> --write <file>`. 🔴 Without `CTXROUTE_REPO_DIR` it wires from the release folder, does not recognise this repo's hooks and LEAVES THEM BESIDE the new ones: every hook doubled, nothing refused (measured 2026-11-27 on a copy).
- Rollback to Node: `Desktop/ctxroute-rs-release/ROLLBACK-TO-NODE.ps1` through the admin door (saved task, saved `settings.json`, Rust daemon stopped by its command line: the daemon runs detached, so stopping the task stops nothing).
- Diagnostics: `bin/ctxroute.exe doctor --settings <file>` and `bin/ctxroute.exe explain ...`, same flags as the Node tools.
- Proven on Windows, Linux and macOS by the port's CI (2026-11-27). IF you run the oracle, it MUST be Node 22 (production's release): Node 24 splits lines on U+2028 and changes case tables. The generator still reads `wiring.json` and `src/hooks` from this repo.
