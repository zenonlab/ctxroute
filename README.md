# ctxroute-rs

A Rust port of ctxroute, the declarative context-injection framework:
knowledge written as Markdown files with a frontmatter, delivered to an AI agent at the exact tool
call that needs it. This port behaves exactly like the Node implementation, as one binary with no
third-party crate.

## Status

- Behaviour: byte-identical to the Node implementation on every input the test suite compares
  (answers, exit codes, state files, journals). The Node repository is the oracle: the
  differential tests spawn it and compare.
- Real use: a replay of real harness tool calls (`crates/ctxroute/tests/real_replay.rs`) gives the
  same answer, state and journal after every action.
- Resources: the long-lived daemon uses less memory and CPU than Node's on the same workload
  (`crates/ctxroute/tests/bench_vs_node.rs` asserts it). A single cold process on a corpus of
  thousands of docs is about as fast as Node's: both spend most of their time reading the files.
- Platforms: Windows serves production; Linux and macOS are green in CI since 2026-11-27 (the
  workflow runs all three and fetches the Node oracle it compares against). A Linux release build
  takes about 23 s.

## Build

```sh
cargo build --release
```

The result is one binary, `target/release/ctxroute` (`ctxroute.exe` on Windows). No crate outside
this workspace is used: JSON, SHA-256, the HTTP client and server and the operating-system calls
are written here.

`tools/compile-in-ram.ps1` runs the same cargo commands with the build directory on a RAM disk and
one build at a time on the machine; it is optional.

## Programs

`ctxroute <program> [args]`:

| Program | Node equivalent | Role |
|---|---|---|
| `hook <name>` | `node src/hooks/<name>.js` | one harness hook (gate, session, reset, turn count, write guard, ...) |
| `daemon` | `node src/hooks/http-server.js` | the long-lived HTTP lane |
| `corpus-tools <tool>` | `node tools/<tool>.js` | lint-corpus, check-collisions, scope-reach |
| `wiring <command>` | `node tools/wiring-generate.js` and the service facts | generate or splice the harness wiring |
| `explain` | `node tools/explain.js` | why a doc is or is not injected for a given action |
| `doctor` | `node tools/doctor.js` | probe every hook and the live wiring |
| `deploy` | `node tools/deploy.js` | reconcile the deployed copy |

`service/` holds the operating-system units and installers (systemd, launchd, Task Scheduler);
they start this binary, found through `CTXROUTE_BIN` or the clone's release build
(`service/ctxroute-bin.sh`, `service/ctxroute-bin.ps1`). `mods/` holds the harness plugins.

## Tests

The differential tests need the Node repository:

```sh
export CTXROUTE_NODE_ORACLE=/path/to/ctxroute   # the Node repository
cargo test --workspace
```

`tools/run-tests.ps1` runs the test executables in resumable slices under a wall-clock budget.

The real-action replay reads its payloads from a directory outside the repository (they are a
user's real commands and paths, never committed): set `CTXROUTE_REPLAY_DIR` and the corpus
variables listed at the top of `crates/ctxroute/tests/real_replay.rs`. Without it, that test says
it skipped.

## Mechanical gates

`cargo run -p ctxroute-gates -- ci --root .` checks, among others: file and crate size, English
ASCII text, no personal data, declared time, space and nested-loop budgets, a parity ledger
against the Node repository (`PORT-LEDGER.tsv`), one owner per address, and a file map
(`FILE-MAP.md`, one line per tracked file). `GATE-BUDGETS.tsv` declares every budget with its
reason.

## License

MIT, see `LICENSE`.
