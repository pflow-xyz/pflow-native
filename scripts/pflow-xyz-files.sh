#!/usr/bin/env bash
#
# pflow-xyz-files.sh — keep the files copied byte-identical from pflow-xyz
# honest: the placement table the app's start screen reads
# (public/placement.json) and the page's own code for it (public/petri-place.js,
# a test fixture: the word list a start screen may not use). Same shape as
# pflow-rs scripts/pflow-xyz-fixtures.sh: pflow-xyz.lock records a sha256 per
# file and the pflow-xyz commit it came from.
#
#   ./scripts/pflow-xyz-files.sh check    every file matches its sha256 in the
#                                         lock. Offline. CI and `make lint` run it.
#   ./scripts/pflow-xyz-files.sh verify   the pflow-xyz checkout (PFLOW_XYZ=) is at
#                                         the locked commit and has those bytes.
#   ./scripts/pflow-xyz-files.sh sync     copy again from a clean checkout and
#                                         rewrite the lock.
#   ./scripts/pflow-xyz-files.sh status   what a checkout has that this does not.
#
# Never edit a copy: change it in pflow-xyz, then sync.

set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
LOCK="$REPO_ROOT/pflow-xyz.lock"
PFLOW_XYZ="${PFLOW_XYZ:-$REPO_ROOT/../pflow-xyz}"

die() { printf '%s\n' "$*" >&2; exit 1; }
if command -v sha256sum >/dev/null 2>&1; then
    sha() { sha256sum "$1" | cut -d' ' -f1; }
else
    sha() { shasum -a 256 "$1" | cut -d' ' -f1; }
fi

[[ -f "$LOCK" ]] || die "pflow-xyz-files.sh: no $LOCK"
rows() { grep -vE '^\s*(#|$)' "$LOCK"; }
locked_commit() {
    sed -nE 's|^# source: github.com/pflow-xyz/pflow-xyz @ ([0-9a-f]{40})$|\1|p' "$LOCK"
}

cmd="${1:-check}"

case "$cmd" in
check)
    fail=0
    while read -r want_sha local_path upstream_path; do
        f="$REPO_ROOT/$local_path"
        [[ -f "$f" ]] || { echo "MISSING $local_path"; fail=1; continue; }
        got_sha="$(sha "$f")"
        if [[ "$got_sha" != "$want_sha" ]]; then
            echo "STALE $local_path (want $want_sha, got $got_sha)"
            fail=1
        fi
    done < <(rows)
    [[ $fail -eq 0 ]] && echo "pflow-xyz-files: all vendored files match $(basename "$LOCK")"
    exit $fail
    ;;
verify)
    [[ -d "$PFLOW_XYZ" ]] || die "pflow-xyz-files.sh: no pflow-xyz checkout at $PFLOW_XYZ"
    want_commit="$(locked_commit)"
    [[ -n "$want_commit" ]] || die "pflow-xyz-files.sh: no '# source: ... @ <40-hex commit>' line in $LOCK"
    got_commit="$(git -C "$PFLOW_XYZ" rev-parse HEAD)"
    [[ "$got_commit" == "$want_commit" ]] \
        || die "pflow-xyz-files.sh: $PFLOW_XYZ is at $got_commit, lock pins $want_commit"
    fail=0
    while read -r want_sha local_path upstream_path; do
        up="$PFLOW_XYZ/$upstream_path"
        [[ -f "$up" ]] || { echo "UPSTREAM-MISSING $upstream_path (for $local_path)"; fail=1; continue; }
        up_sha="$(sha "$up")"
        if [[ "$up_sha" != "$want_sha" ]]; then
            echo "UPSTREAM-MISMATCH $upstream_path @ $want_commit is $up_sha, lock says $want_sha"
            fail=1
        fi
    done < <(rows)
    [[ $fail -eq 0 ]] && echo "pflow-xyz-files: every locked file is byte-identical to pflow-xyz @ $want_commit"
    exit $fail
    ;;
status)
    [[ -d "$PFLOW_XYZ" ]] || die "pflow-xyz-files.sh: no pflow-xyz checkout at $PFLOW_XYZ"
    while read -r want_sha local_path upstream_path; do
        up="$PFLOW_XYZ/$upstream_path"
        [[ -f "$up" ]] || { echo "$local_path: upstream $upstream_path missing"; continue; }
        up_sha="$(sha "$up")"
        if [[ "$up_sha" == "$want_sha" ]]; then
            echo "$local_path: in sync"
        else
            echo "$local_path: STALE — upstream is $up_sha, locked at $want_sha"
        fi
    done < <(rows)
    ;;
sync)
    [[ -d "$PFLOW_XYZ" ]] || die "pflow-xyz-files.sh: no pflow-xyz checkout at $PFLOW_XYZ"
    git -C "$PFLOW_XYZ" diff --quiet && git -C "$PFLOW_XYZ" diff --cached --quiet \
        || die "pflow-xyz-files.sh: $PFLOW_XYZ has uncommitted changes; files are vendored from a committed state only"
    commit="$(git -C "$PFLOW_XYZ" rev-parse HEAD)"
    tmp="$(mktemp)"
    {
        echo "# $(basename "$LOCK") — files copied byte-identical from pflow-xyz."
        echo "#"
        echo "# Never edit a copy. Change it in pflow-xyz, then run"
        echo "# ./scripts/pflow-xyz-files.sh sync. 'check' fails the build otherwise."
        echo "#"
        echo "# source: github.com/pflow-xyz/pflow-xyz @ ${commit}"
        echo "#"
        echo "# <sha256>  <path in this repo>  <path in pflow-xyz>"
    } >"$tmp"
    while read -r _ local_path upstream_path; do
        up="$PFLOW_XYZ/$upstream_path"
        [[ -f "$up" ]] || die "pflow-xyz-files.sh: upstream $upstream_path not found"
        mkdir -p "$(dirname "$REPO_ROOT/$local_path")"
        cp "$up" "$REPO_ROOT/$local_path"
        echo "$(sha "$up")  $local_path  $upstream_path" >>"$tmp"
    done < <(rows)
    mv "$tmp" "$LOCK"
    echo "pflow-xyz-files: synced from pflow-xyz @ ${commit}"
    ;;
*)
    die "pflow-xyz-files.sh: unknown command '$cmd' (check|verify|sync|status)"
    ;;
esac
