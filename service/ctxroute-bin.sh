# =======================================================================
# THE ONE RULE that names the shipped binary for the POSIX service scripts.
# Sourced, never run:  . "$HERE/ctxroute-bin.sh"; ctxroute_resolve_bin "$REPO"
# Then "$CTXROUTE_BINARY" holds the ABSOLUTE path of an executable file, or the
# calling script has already left with status 1 and a named refusal.
# =======================================================================
#
# WARNING: RESOLVED ONCE, IN THIS ORDER, AND NOWHERE ELSE: `CTXROUTE_BIN` when it
#    is set and non-empty (an adopter who installed the binary elsewhere says so),
#    else `<clone>/target/release/ctxroute` (what `cargo build --release` leaves in
#    the clone). install-linux.sh, install-macos.sh, verify-responds.sh and
#    verify-window.sh all source THIS file: a second spelling of the rule in any of
#    them would be the copy that diverges at the first edit.
# STOP: NO SEARCH OF PATH, NO GUESS, NO FALL BACK TO `node`. systemd and launchd do
#    not search PATH and do not expand a shell, so a unit must carry an ABSOLUTE
#    path to a file that EXISTS and is EXECUTABLE; anything else is refused here,
#    before a unit is written, because a unit pointing at nothing installs
#    cleanly and then serves nobody, in silence.
# WARNING: A path containing whitespace is refused too: ExecStart splits on it, and
#    a `sed` substitution of a plist entry breaks on `|` and `&` (a real limitation
#    of those formats, stated rather than pretended away).
# =======================================================================

ctxroute_resolve_bin() {
  if [ -n "${CTXROUTE_BIN:-}" ]; then
    CTXROUTE_BINARY="$CTXROUTE_BIN"
    ctxroute_bin_source="CTXROUTE_BIN"
  else
    CTXROUTE_BINARY="$1/target/release/ctxroute"
    ctxroute_bin_source="the clone's release build"
  fi
  case "$CTXROUTE_BINARY" in
    /*) ;;
    *)
      echo "ctxroute REFUSED: the binary \`$CTXROUTE_BINARY\` (from $ctxroute_bin_source) is not an" >&2
      echo "  ABSOLUTE path. A supervisor does not search PATH and does not know the" >&2
      echo "  directory this script ran from. Set CTXROUTE_BIN to an absolute path." >&2
      exit 1
      ;;
  esac
  case "$CTXROUTE_BINARY" in
    *[[:space:]]*|*'|'*|*'&'*)
      echo "ctxroute REFUSED: the binary path \`$CTXROUTE_BINARY\` contains whitespace, \`|\` or \`&\`." >&2
      echo "  ExecStart splits on whitespace and the plist substitution breaks on the" >&2
      echo "  other two. Install the binary under a plain path and set CTXROUTE_BIN." >&2
      exit 1
      ;;
  esac
  if [ ! -f "$CTXROUTE_BINARY" ] || [ ! -x "$CTXROUTE_BINARY" ]; then
    echo "ctxroute REFUSED: the binary \`$CTXROUTE_BINARY\` (from $ctxroute_bin_source) is not an" >&2
    echo "  executable file. Build it (\`cargo build --release\` in the clone) or point" >&2
    echo "  CTXROUTE_BIN at the installed one. Nothing was installed or probed." >&2
    exit 1
  fi
}
