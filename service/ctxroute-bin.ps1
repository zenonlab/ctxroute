# =======================================================================
# THE ONE RULE that names the shipped binary for the Windows service scripts.
# Dot-sourced, never run:  . (Join-Path $Here 'ctxroute-bin.ps1')
#                          $bin = Resolve-CtxrouteBinary -Clone $Repo [-Explicit $Bin]
# Returns the ABSOLUTE path of an existing ctxroute.exe, or THROWS a named refusal.
# =======================================================================
#
# WARNING: RESOLVED IN THIS ORDER, AND NOWHERE ELSE: `-Explicit` when a caller
#    passes the path it already resolved (install-windows.ps1 hands it to the
#    boot task, which runs as SYSTEM, whose environment has no CTXROUTE_BIN),
#    else `CTXROUTE_BIN` when set and non-empty, else
#    `<clone>\target\release\ctxroute.exe` (what `cargo build --release` leaves in
#    the clone). install-windows.ps1 and reconcile-adapter-windows.ps1 both
#    dot-source THIS file: a second spelling of the rule would be the copy that
#    diverges at the first edit.
# STOP: NO SEARCH OF PATH, NO GUESS, NO FALL BACK TO node.exe. The task's action
#    must carry an ABSOLUTE path to a file that EXISTS, or the task registers
#    cleanly and then serves nobody, in silence; anything else is refused here,
#    before a task is registered.
# =======================================================================

function Resolve-CtxrouteBinary([string]$Clone, [string]$Explicit = '') {
  if ($Explicit) {
    $bin = $Explicit; $from = '-Bin'
  } elseif ($env:CTXROUTE_BIN) {
    $bin = $env:CTXROUTE_BIN; $from = 'CTXROUTE_BIN'
  } else {
    $bin = Join-Path $Clone 'target\release\ctxroute.exe'; $from = "the clone's release build"
  }
  if (-not [IO.Path]::IsPathRooted($bin) -or $bin -match '^[\\/][^\\/]') {
    throw "ctxroute REFUSED: the binary '$bin' (from $from) is not an ABSOLUTE path. Task Scheduler does not know the directory this script ran from. Set CTXROUTE_BIN to an absolute path."
  }
  if (-not (Test-Path -LiteralPath $bin -PathType Leaf)) {
    throw "ctxroute REFUSED: the binary '$bin' (from $from) is not a file. Build it (cargo build --release in the clone) or point CTXROUTE_BIN at the installed one. Nothing was registered."
  }
  if ([IO.Path]::GetExtension($bin) -ne '.exe') {
    throw "ctxroute REFUSED: the binary '$bin' (from $from) is not an .exe, so Windows cannot execute it. Point CTXROUTE_BIN at ctxroute.exe."
  }
  return $bin
}
