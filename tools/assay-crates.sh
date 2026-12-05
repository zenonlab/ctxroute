#!/bin/sh
# Plays the tests of each named crate, one cargo call per crate, and reports them in assay's runner
# protocol (`assay: <crate> green|red <ms>`, `assay-red: <crate> <first red line>`): assay then keeps
# the foreground inside its budget and sends the other crates to its background queue.
#   sh tools/assay-crates.sh <crate>...      (assay.conf, step `test`)
# Exit codes: 0 = every crate green; 1 = a crate red (stops there: the first red ends the foreground).
# WARNING: one call per crate, never one `cargo test -p a -p b`: assay judges and times each crate on
# its own, which a combined run cannot say.
set -u
now() { date +%s%3N; }
for crate in "$@"; do
    start=$(now)
    out=$(powershell -NoProfile -File tools/compile-in-ram.ps1 test -q -p "$crate" 2>&1)
    code=$?
    ms=$(( $(now) - start ))
    printf '%s\n' "$out"
    if [ "$code" -eq 0 ]; then
        echo "assay: $crate green $ms"
    else
        echo "assay: $crate red $ms"
        first=$(printf '%s\n' "$out" | grep -m1 -E 'FAILED|panicked|OVER BUDGET|REFUSED|^error')
        echo "assay-red: $crate ${first:-exit code $code}"
        exit 1
    fi
done
