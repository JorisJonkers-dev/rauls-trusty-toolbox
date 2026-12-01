#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-only
# Keeps the repository's Actions caches to main's newest copy of each.
#
# The repository has a 10 GB cache budget, and GitHub evicts the least recently used caches beyond it. Every push to
# main saves new copies of the build caches (their keys end in hashes of the lock files and the toolchain), so old
# copies used to fill the budget, and the release build's caches, used once per release, were evicted before the next
# release: every release compiled from nothing. This script deletes:
#   - every cache saved on another ref than main (pull requests restore main's caches; theirs are never reused);
#   - on main, every cache with a newer one of the same name: the key without its trailing hash segments.
#
# Usage: GH_TOKEN=... GITHUB_REPOSITORY=owner/repo scripts/ci/prune-caches.sh [--dry-run] | scripts/ci/prune-caches.sh --self-test
# The token needs `actions: write`.
set -euo pipefail

# The name a cache key shares with its other copies: the key without its trailing hexadecimal segments (8 or more
# digits), for example v0-rust-test-Linux-x64-026af06a-ebfe180a -> v0-rust-test-Linux-x64.
cache_name() { sed -E 's/(-[0-9a-f]{8,})+$//'; }

# Reads "<id> <ref> <created_at> <key>" lines on stdin; prints the ids to delete, one per line.
to_delete() {
  while read -r id ref created key; do
    printf '%s\t%s\t%s\t%s\n' "$id" "$ref" "$created" "$(printf '%s' "$key" | cache_name)"
  done | sort -t$'\t' -k3,3r | awk -F'\t' -v main="refs/heads/main" '
    $2 != main { print $1; next }
    seen[$4]++ { print $1 }'
}

if [ "${1:-}" = --self-test ]; then
  fail=0
  got="$(printf '%s\n' \
    "1 refs/heads/main 2026-12-01T10:00:00Z v0-rust-test-Linux-x64-026af06a-aaaaaaaa" \
    "2 refs/heads/main 2026-12-01T12:00:00Z v0-rust-test-Linux-x64-026af06a-bbbbbbbb" \
    "3 refs/heads/main 2026-12-01T09:00:00Z v0-rust-lint-Linux-x64-026af06a-aaaaaaaa" \
    "4 refs/pull/9/merge 2026-12-01T13:00:00Z v0-rust-lint-Linux-x64-026af06a-cccccccc" \
    "5 refs/heads/main 2026-11-01T09:00:00Z cargo-packager-Linux-X64-0.11.8" \
    "6 refs/heads/main 2026-12-01T08:00:00Z mise-v1-linux-x64-ubuntu26-p692-30ac96af84d509c730a7e3710d92f04669adda98e836d4127718cfaa28e51dce" \
    "7 refs/heads/main 2026-12-01T07:00:00Z mise-v1-linux-x64-ubuntu26-p692-11ac96af84d509c730a7e3710d92f04669adda98e836d4127718cfaa28e51dce" \
    | to_delete | sort | paste -sd' ' -)"
  [ "$got" = "1 4 7" ] || { echo "FAIL to_delete: want '1 4 7' got '$got'"; fail=1; }
  [ "$(echo cargo-packager-Linux-X64-0.11.8 | cache_name)" = cargo-packager-Linux-X64-0.11.8 ] || { echo "FAIL name"; fail=1; }
  [ "$fail" = 0 ] && echo "prune-caches.sh self-test passed"
  exit "$fail"
fi

dry=false
[ "${1:-}" = --dry-run ] && dry=true
repo="${GITHUB_REPOSITORY:?}"
list="$(gh api --paginate "repos/$repo/actions/caches?per_page=100" \
  --jq '.actions_caches[] | "\(.id) \(.ref) \(.created_at) \(.key)"')"
ids="$(printf '%s\n' "$list" | grep . | to_delete || true)"
n=0
for id in $ids; do
  line="$(printf '%s\n' "$list" | awk -v id="$id" '$1 == id')"
  echo "delete: $line"
  if [ "$dry" = false ]; then
    # A cache another run deleted meanwhile is gone already.
    gh api -X DELETE "repos/$repo/actions/caches/$id" >/dev/null 2>&1 || echo "  (already gone)"
  fi
  n=$((n + 1))
done
echo "$n of $(printf '%s\n' "$list" | grep -c . || true) caches deleted$([ "$dry" = true ] && echo ' (dry run)')"
