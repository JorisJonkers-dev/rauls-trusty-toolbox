#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-only
# Proves the test runs wrote nothing outside the repository. `before` records the runner's real Toolbox folders and
# its system temporary folder; `after` fails when the repository has an untracked file that git does not ignore, or
# when either of those places gained an entry during the run. Run `before` right before the test step and `after`
# after the last one (docs/TESTING.md "Where tests may write").
# Usage: scripts/ci/test-isolation.sh before|after
set -euo pipefail
mode="${1:?usage: test-isolation.sh before|after}"
state="${RUNNER_TEMP:-${TMPDIR:-/tmp}}/test-isolation"
mkdir -p "$state"

# The places a test must never write to: the Toolbox folders of the person under HOME, and the system temporary folder.
listing() {
  for folder in \
    "$HOME/.config/raul" "$HOME/.local/share/raul" "$HOME/.local/state/raul" \
    "$HOME/Library/Application Support/raul" "$HOME/Library/Logs/raul" \
    "$HOME/AppData/Roaming/raul" "$HOME/AppData/Local/raul"; do
    [ -e "$folder" ] && find "$folder" -print
  done
  tmp="${TMPDIR:-/tmp}"
  find "$tmp" -mindepth 1 -maxdepth 1 -print 2>/dev/null || true
}

case "$mode" in
  before)
    listing | sort > "$state/before.txt"
    ;;
  after)
    listing | sort > "$state/after.txt"
    failed=0
    if ! diff -u "$state/before.txt" "$state/after.txt" > "$state/diff.txt"; then
      echo "::error title=Test isolation::a test run added entries to the runner's Toolbox folders or temporary folder:"
      grep '^+[^+]' "$state/diff.txt" | head -n 50
      failed=1
    fi
    untracked="$(git status --porcelain --untracked-files=all | grep '^??' || true)"
    if [ -n "$untracked" ]; then
      echo "::error title=Test isolation::a test run left untracked files that git does not ignore:"
      echo "$untracked" | head -n 50
      failed=1
    fi
    [ "$failed" = 0 ] || exit 1
    echo "test isolation: nothing written outside the repository"
    ;;
  *)
    echo "usage: test-isolation.sh before|after" >&2
    exit 2
    ;;
esac
