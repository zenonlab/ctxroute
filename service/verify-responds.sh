#!/bin/sh
# =======================================================================
# "DOES THE DAEMON ANSWER?" - the ONE proof, shared by the three OSes.
# Usage: sh service/verify-responds.sh <port> [address]
# =======================================================================
#
# STOP: A REAL REQUEST, NEVER "the process exists". A daemon process whose socket is
#    not bound, a supervisor that started the wrong file, a daemon that died
#    right after starting - all three look perfect in a process listing. The
#    only decidable question is whether an HTTP POST on the hook lane comes
#    back with parseable JSON, so that is the only question asked here.
#
# WARNING: NO NODE: the POST is curl's, and "the body parses as JSON" is asked of the
#    shipped binary (`<binary> wiring check-json <file>`, the same JSON grammar
#    the daemon speaks), resolved by `ctxroute-bin.sh` (CTXROUTE_BIN, else
#    `<clone>/target/release/ctxroute`), before the first request.
#
# WARNING: THE PORT IS RECEIVED, NEVER RE-TYPED. Each OS installer derives it from the
#    unit it just installed (Linux: `ListenStream=` in the socket unit - macOS:
#    `Sockets`/`Listeners`/`SockServiceName` in the plist - in both cases the one
#    place the address lives, because in both cases the SUPERVISOR is what binds
#    it) or, on Windows where the Task Scheduler schema has NO element for it,
#    from the configuration's resolution (`ctxroute wiring service-facts port`,
#    its default `DEFAULT_HTTP_PORT` when none is declared). A number written again in this file
#    would be a second truth, and the day the unit moved its port this proof
#    would quietly test nothing.
#
# WARNING: THE LOOP IS A BOUND, NOT A VERDICT - and the motive is DECLARED. The
#    supervisor starts the process on its own schedule and NO operating system
#    event says "the port is now bound": distinguishing "still starting" from
#    "never will" is the undecidable case, and a bound is the only honest
#    answer. Exhaustion FAILS LOUDLY and names what it could not reach; it is
#    NEVER read as a health verdict about a live process.
# MEASURE: On Linux nothing is actually waited for: systemd owns the listening socket
#    from `enable --now`, so the very first connection queues in the kernel
#    backlog and IS what starts the instance. The bound only pays on the two
#    eager OSes.
#
# STOP: THIS FILE IS ALSO WHAT THE OPERATOR RUNS AFTER A MANUAL INSTALL. Keep it
#    free of any CI assumption: no runner variable, no GitHub syntax.
# =======================================================================
set -eu

PORT="${1:?usage: verify-responds.sh <port> [address]}"
HERE=$(cd "$(dirname "$0")" && pwd)
REPO=$(cd "$HERE/.." && pwd)
. "$HERE/ctxroute-bin.sh"
ctxroute_resolve_bin "$REPO"
BIN="$CTXROUTE_BINARY"
# WARNING: THE ADDRESS IS RECEIVED TOO, like the port (2026-10-01). The Windows
#    installer binds a DECLARED address by default (the dedicated adapter, outside
#    127.0.0.0/8) and prints it; probing the loopback there asks a socket nobody
#    holds. Absent => 127.0.0.1, the published default and what the Linux and
#    macOS units bind. Named ADDRESS and never HOST: some shells export HOST.
ADDRESS="${2:-127.0.0.1}"
ATTEMPTS="${CTXROUTE_VERIFY_ATTEMPTS:-30}"

# WARNING: A PER-ATTEMPT CEILING, AND IT IS NOT DECORATION. Under socket activation the
#    SUPERVISOR owns the listening socket, so a connection is ACCEPTED even when
#    the instance behind it never answers - a daemon that started and bound the
#    wrong address leaves this request hanging for ever instead of failing. With
#    no ceiling the whole loop would block on its first attempt and the bound
#    below would never apply. Exhaustion is reported by curl as exit 28, which
#    reads differently from a refusal (exit 7) on purpose: accepted-and-mute is
#    not the same defect as nothing-is-there.
ATTEMPT_TIMEOUT="${CTXROUTE_VERIFY_TIMEOUT:-20}"
URL="http://$ADDRESS:$PORT/?frame=1&frames=1"
OUT="ctxroute-verify-response.json"

# WARNING: A payload of the shape the harness really posts (official hook contract):
#    the daemon answers `{}` when it has nothing to say, which is a SUCCESS -
#    we prove the LANE, never the content of an injection (that is what the
#    daemon's differential against Node proves, byte for byte:
#    crates/ctxroute/tests/daemon_differential.rs).
BODY='{"hook_event_name":"PreToolUse","tool_name":"Read","tool_input":{"file_path":"service/README.md"},"session_id":"ctxroute-service-units-proof","transcript_path":"","cwd":"."}'

i=0
while [ "$i" -lt "$ATTEMPTS" ]; do
  code=$(curl -sS -o "$OUT" -w '%{http_code}' --max-time "$ATTEMPT_TIMEOUT" -X POST "$URL" \
    -H 'content-type: application/json' -d "$BODY" 2>/dev/null || echo 000)
  if [ "$code" = "200" ]; then
    # WARNING: 200 alone is not the proof: a supervisor-managed reverse proxy or a
    #    stray server could answer anything. The body must PARSE as JSON, the
    #    documented output format of a hook. A body that does not parse is a named
    #    refusal of the binary (status 2), fatal under `set -e`.
    "$BIN" wiring check-json "$OUT"
    echo "OK - the daemon answered 200 with parseable JSON on $ADDRESS:$PORT"
    rm -f "$OUT"
    exit 0
  fi
  i=$((i + 1))
  sleep 1
done

rm -f "$OUT"
echo "THE DAEMON NEVER ANSWERED on $ADDRESS:$PORT after $ATTEMPTS attempts." >&2
echo "The unit was accepted by the supervisor and nothing served the lane -" >&2
echo "that is a DEFECT of the unit or of the wiring, not a missing measurement." >&2
exit 1
