# Runs the workspace's test executables in SLICES that each end before a wall-clock budget, and
# RESUMES where the previous slice stopped: the full suite never has to fit one short command.
#   1. powershell -File tools/compile-in-ram.ps1 build --tests --workspace --message-format=json > R:\tmp\tests.jsonl
#   2. powershell -File tools/run-tests.ps1 -List R:\tmp\tests.jsonl      (repeat while it exits 3)
# Settings (environment, all optional):
#   CTXROUTE_RS_TARGET          build directory, where the progress file lives (default R:\cargo-target\ctxroute-rs)
#   CTXROUTE_RS_TEST_SLICE_S    stop STARTING new executables after this many seconds (default 7)
#   CTXROUTE_RS_TEST_WHOLE_S    hard end of a slice: a running executable past it is stopped and
#                               run first by the next slice (default 9)
# Exit codes: 0 = every executable passed; 3 = slice over, run again to resume; 1 = an executable
# failed (its failing lines are printed, the progress file keeps the passed ones); 2 = bad input.
# WARNING: An executable is "passed" for ITS file and modification time only: a rebuilt test is run
# again, never trusted from an older pass.
# WARNING: The list comes from cargo itself (`profile.test` artifacts), never from a directory
# listing: deps\ also holds binaries and stale executables of removed tests.
param([Parameter(Mandatory = $true)][string]$List)
$ErrorActionPreference = 'Stop'
$target = if ($env:CTXROUTE_RS_TARGET) { $env:CTXROUTE_RS_TARGET } else { 'R:\cargo-target\ctxroute-rs' }
$slice = if ($env:CTXROUTE_RS_TEST_SLICE_S) { [double]$env:CTXROUTE_RS_TEST_SLICE_S } else { 7 }
# The hard end of one slice: the 10 s a command may take, minus this script's own start.
$whole = if ($env:CTXROUTE_RS_TEST_WHOLE_S) { [double]$env:CTXROUTE_RS_TEST_WHOLE_S } else { 9 }
if (-not (Test-Path $List)) { Write-Host "REFUSED: no list at $List (step 1 writes it)"; exit 2 }
$exes = @()
foreach ($line in Get-Content $List) {
    if (-not $line.StartsWith('{')) { continue }
    $o = $line | ConvertFrom-Json
    if ($o.reason -eq 'compiler-artifact' -and $o.profile.test -and $o.executable) { $exes += $o.executable }
}
$exes = $exes | Sort-Object -Unique
if ($exes.Count -eq 0) { Write-Host "REFUSED: $List names no test executable"; exit 2 }
$progress = Join-Path $target 'test-progress.txt'
$passed = @{}
if (Test-Path $progress) { foreach ($l in Get-Content $progress) { $passed[$l] = $true } }
$clock = [Diagnostics.Stopwatch]::StartNew()
$done = 0
foreach ($exe in $exes) {
    $key = "$exe|$((Get-Item $exe).LastWriteTimeUtc.Ticks)"
    if ($passed.ContainsKey($key)) { $done++; continue }
    if ($clock.Elapsed.TotalSeconds -ge $slice) {
        Write-Host "SLICE OVER: $done of $($exes.Count) passed so far; run again to resume"
        exit 3
    }
    # The executable gets what is left of the WHOLE budget; past it, ONLY its own process tree is
    # stopped and the slice ends as "resume", never as a failure: a cut test proved nothing either way.
    $log = Join-Path $target 'test-current.log'
    $p = Start-Process $exe -NoNewWindow -PassThru -RedirectStandardOutput $log -RedirectStandardError "$log.err"
    $null = $p.Handle
    $left = [int](($whole - $clock.Elapsed.TotalSeconds) * 1000)
    if (-not $p.WaitForExit([Math]::Max($left, 1))) {
        taskkill /T /F /PID $p.Id | Out-Null
        Write-Host "SLICE OVER: $(Split-Path $exe -Leaf) did not finish within this slice; it runs first next time ($done of $($exes.Count) passed so far)"
        exit 3
    }
    if ($p.ExitCode -ne 0) {
        Write-Host "FAILED: $exe (exit $($p.ExitCode))"
        (Get-Content $log, "$log.err") | Where-Object { $_ -match 'panicked|assert|left:|right:|FAILED|error' } | Select-Object -First 12 | ForEach-Object { Write-Host "  $_" }
        exit 1
    }
    Add-Content -Path $progress -Value $key
    $done++
}
Write-Host "ALL PASSED: $done test executable(s)"
exit 0
