#!/usr/bin/env bash
# The three-OS proof of work not yet released, and the ONLY way it reaches the public repository.
#
#   tools/ci-probe.sh check   runs the judges below and keeps their green verdict for these exact
#                             bytes (each step then fits a short command window)
#   tools/ci-probe.sh push    pushes ONE parentless commit of this tree to `ci-probe-rust` and ONE
#                             of the Node oracle's tree (workflows removed) to `ci-probe-rust-oracle`
#   tools/ci-probe.sh clean   deletes both branches. NOT the routine (maintainer decision,
#                             2026-12-04): the branches STAY, each push overwrites them (`+`), so
#                             reading a verdict never creates and deletes a branch again.
#
# Needs: CTXROUTE_PROBE_TOKEN (a token allowed to push to the repository), CTXROUTE_PROBE_AUTHOR
# ('Name <address>', the project's public identity; push only), CTXROUTE_NODE_ORACLE (the
# Node repository), PERSONAL_DATA_GUARD_TERMS_FILE (the maintainer's private list, kept OUTSIDE every
# repository), CTXROUTE_LANGUAGE_DOC (the maintainer's language doc, judged by G24). Optional: CTXROUTE_PROBE_REPO (default the public repository), CTXROUTE_GATES_BIN (a
# built ctxroute-gates, default `cargo gates`), ASSAY_BIN (the shared gates, default `assay` on the PATH:
# `cargo install --git https://github.com/zenonlab/assay assay`), CTXROUTE_PROBE_DRY (every check, then stop before
# the push: the commits are built locally, nothing leaves).
#
# WARNING: whatever is pushed here is public for good: GitHub keeps a deleted branch's commits
# reachable by their id and keeps the run logs. So this script REFUSES, before anything leaves:
#   - without the private list (a scan without it cannot see a name, measured 2026-11-27: the list
#     had never been set and the personal-data gate said "unknown" on every run);
#   - with uncommitted changes in either repository (the scan reads the working tree, the push
#     sends HEAD: they must be the same bytes);
#   - unless this repository's gates are green (personal data WITH the list, English, the rest)
#     and the shared personal-data gates (`assay gates --only email,fleet-ip,identity,private-word`,
#     WITH the list) find nothing in either repository.
# No local history leaves the machine: both commits have no parent.
set -euo pipefail

die() { echo "REFUSED: $*" >&2; exit 1; }

mode=${1:-}
[ "$mode" = push ] || [ "$mode" = check ] || [ "$mode" = clean ] || die "usage: tools/ci-probe.sh check|push|clean"
[ -n "${CTXROUTE_PROBE_TOKEN:-}" ] || die "CTXROUTE_PROBE_TOKEN is not set"
repo=${CTXROUTE_PROBE_REPO:-github.com/zenonlab/ctxroute}
url="https://x-access-token:${CTXROUTE_PROBE_TOKEN}@${repo}.git"
rs=$(git rev-parse --show-toplevel)

if [ "$mode" = clean ]; then
  git -C "$rs" push -q "$url" :refs/heads/ci-probe-rust :refs/heads/ci-probe-rust-oracle
  left=$(git ls-remote "https://${repo}.git" 'refs/heads/ci-probe-*' | wc -l)
  [ "$left" -eq 0 ] || die "$left probe branch(es) still on the remote"
  echo "probe branches deleted"
  exit 0
fi

n=${CTXROUTE_NODE_ORACLE:-}
[ -n "$n" ] && [ -d "$n/.git" ] || die "CTXROUTE_NODE_ORACLE does not name the Node repository"
terms=${PERSONAL_DATA_GUARD_TERMS_FILE:-}
[ -n "$terms" ] && [ -r "$terms" ] || die "PERSONAL_DATA_GUARD_TERMS_FILE is not set or unreadable: nothing is published without the private list"
# The maintainer's language doc (G24: at most 2,800 characters, every word of the vocabulary). It
# changes only when the language does, so it is judged HERE, before publishing, never on every write.
langdoc=${CTXROUTE_LANGUAGE_DOC:-}
[ -n "$langdoc" ] && [ -r "$langdoc" ] || die "CTXROUTE_LANGUAGE_DOC is not set or unreadable: nothing is published without judging the language doc"
for r in "$rs" "$n"; do
  [ -z "$(git -C "$r" status --porcelain --untracked-files=no)" ] || die "uncommitted changes in $r: commit them, the scan must read what is pushed"
done

assay=${ASSAY_BIN:-$(command -v assay || true)}
[ -n "$assay" ] && [ -x "$assay" ] || die "assay is missing (ASSAY_BIN, or cargo install --git https://github.com/zenonlab/assay assay)"
# The personal-data half of the shared gates. English and machine paths are judged by this repository's
# own stricter gates (G5 ASCII, G6 account paths); the frozen oracle keeps the scope its Node scanner had.
personal=email,fleet-ip,identity,private-word
# A green verdict is KEPT for the exact bytes it judged: both trees (clean, checked above), the
# private list, the language doc and the gates binary. `check` judges and keeps; `push` reuses a kept verdict for the
# same key and judges again otherwise, so it never publishes bytes no judge has read.
# WARNING: never drop a part of the key: a verdict reused for other bytes is a publication unjudged.
gates_id=$([ -n "${CTXROUTE_GATES_BIN:-}" ] && git hash-object "$CTXROUTE_GATES_BIN" || echo cargo-gates)
key="$(git -C "$rs" rev-parse 'HEAD^{tree}') $(git -C "$n" rev-parse 'HEAD^{tree}') $(git hash-object "$terms") $(git hash-object "$langdoc") $gates_id $(git hash-object "$assay")"
verdict="$(git -C "$rs" rev-parse --absolute-git-dir)/ci-probe-verdict"
if [ "$mode" = push ] && [ "$(cat "$verdict" 2>/dev/null)" = "$key" ]; then
  echo "judges green on these exact bytes (kept verdict): not judged again"
else
  # The two judges read different trees, so they run side by side; each verdict is waited for.
  (cd "$n" && "$assay" gates --only "$personal" && cd "$rs" && "$assay" gates --only "$personal") > /dev/null 2>&1 &
  scan_pid=$!
  if [ -n "${CTXROUTE_GATES_BIN:-}" ]; then
    gates_ok=0; (cd "$rs" && "$CTXROUTE_GATES_BIN" ci --root .) > /dev/null || gates_ok=$?
  else
    gates_ok=0; (cd "$rs" && cargo gates) > /dev/null || gates_ok=$?
  fi
  scan_ok=0; wait "$scan_pid" || scan_ok=$?
  rm -f "$verdict"
  [ "$gates_ok" -eq 0 ] || die "this repository's gates are red (run them to read why)"
  [ "$scan_ok" -eq 0 ] || die "personal data in a repository, or the shared gates could not measure (run assay gates --only $personal there to read why)"
  echo "$key" > "$verdict"
  if [ "$mode" = check ]; then
    echo "judges green, verdict kept for these bytes: push now publishes without judging again"
    exit 0
  fi
fi

author=${CTXROUTE_PROBE_AUTHOR:-}
[[ "$author" =~ ^([^<>]+)\ \<([^<>@\ ]+@[^<>\ ]+)\>$ ]] || die "CTXROUTE_PROBE_AUTHOR must read 'Name <address>': the public identity of the commits, never a personal one"
export GIT_AUTHOR_NAME="${BASH_REMATCH[1]}" GIT_AUTHOR_EMAIL="${BASH_REMATCH[2]}"
export GIT_COMMITTER_NAME="$GIT_AUTHOR_NAME" GIT_COMMITTER_EMAIL="$GIT_AUTHOR_EMAIL"

idx=$(mktemp -u)
GIT_INDEX_FILE="$idx" git -C "$n" read-tree HEAD
GIT_INDEX_FILE="$idx" git -C "$n" rm -q -r --cached --ignore-unmatch .github
node_tree=$(GIT_INDEX_FILE="$idx" git -C "$n" write-tree); rm -f "$idx"
oracle=$(git -C "$n" commit-tree "$node_tree" -m "ci probe: Node oracle for the Rust port")

idx=$(mktemp -u)
GIT_INDEX_FILE="$idx" git -C "$rs" read-tree HEAD
blob=$(git -C "$rs" show HEAD:.github/workflows/ci.yml \
  | sed -e 's/branches: \[master\]/branches: [master, ci-probe-rust]/' \
        -e 's/NODE_ORACLE_REF: master/NODE_ORACLE_REF: ci-probe-rust-oracle/' \
  | git -C "$rs" hash-object -w --stdin)
GIT_INDEX_FILE="$idx" git -C "$rs" update-index --cacheinfo "100644,$blob,.github/workflows/ci.yml"
tree=$(GIT_INDEX_FILE="$idx" git -C "$rs" write-tree); rm -f "$idx"
probe=$(git -C "$rs" commit-tree "$tree" -m "ci probe: Rust port on three OSes")
[ "$(git -C "$rs" show "$probe:.github/workflows/ci.yml" | grep -c 'ci-probe-rust')" -eq 2 ] || die "the workflow was not widened to the probe branches"

if [ -n "${CTXROUTE_PROBE_DRY:-}" ]; then
  echo "dry run, nothing pushed: oracle=$oracle rust=$probe"
  exit 0
fi
git -C "$n" push -q "$url" "+$oracle:refs/heads/ci-probe-rust-oracle"
git -C "$rs" push -q "$url" "+$probe:refs/heads/ci-probe-rust"
echo "pushed: oracle=$oracle rust=$probe"
