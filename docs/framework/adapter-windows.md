---
match: [reconcile-adapter-windows.ps1, ctxroute-adapter.task.xml, declare-http-address.js]
mode: smart
threshold: 57
---
# service/ — the Windows dedicated adapter (WINDOWS ONLY, 2026-09-03) (1/7)
🔑 **WHY IT EXISTS.** libuv calls `WSAIoctl(SIO_TCP_INITIAL_RTO, MaxSynRetransmissions=0)` whenever the destination passes `uv__is_loopback()` — a LITERAL test on the address bytes (first byte 127, or exactly `::1`). On such an address Windows NEVER retransmits a lost SYN, so an ordinary client micro-stall loses every connection in flight at once. Binding outside `127.0.0.0/8` does not defeat that test: it LEAVES the domain where it applies, and libuv answers correctly for the new address. **Never call this a workaround** — that framing was made and corrected on 2026-09-02.
🛑 **WINDOWS ONLY.** `SIO_TCP_INITIAL_RTO` is a Winsock ioctl with no Unix counterpart (verified in libuv `src/unix/tcp.c`, 2026-09-02). Linux and macOS need none of this and are socket-activated anyway. The published default stays `127.0.0.1` on all three: **the OS difference lives in the DEPLOYMENT PROFILE, never in an `if (win32)` in the engine.**
🛑 **THE SetupAPI IS THE ONLY ADMISSIBLE PATH — read at Microsoft, 2026-09-02, not probed.** `hdwwiz` is the documented GUI and needs a human · `devcon` is WDK-only and not redistributable · `devgen` is WDK-only AND its own page says *"not allowed to be redistributed and should not be used for production scenarios"*. And the two tools Windows DOES ship cannot do it: `netcfg` knows only the classes `p|s|c` and an adapter is none of them; `pnputil` manages driver PACKAGES and has no verb that creates a device. `netloop.inf` ships with Windows, so no third-party driver is ever installed.
More of this doc arrives when a gesture names its subject: `adapter-windows-part2.md` to `adapter-windows-part7.md`.
