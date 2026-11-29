#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-only
# The coverage gate (docs/COVERAGE.md). MIN percent (70 unless set) of the executable lines a change adds or edits must
# run in a test. With TOTAL_IN (a folder from the repository root) and TOTAL_MIN, that percent of all the folder's lines
# must run too: set them only when every test of the folder ran. Run it from the workspace root that wrote the LCOV
# file. Without a base revision in the checkout (a first push, a shallow clone) there is no change to compare, and only
# the total is checked.
# Usage: BASE=<sha> [MIN=70] [TOTAL_IN=<folder> TOTAL_MIN=<percent>] scripts/ci/coverage-gate.sh <lcov file>
set -euo pipefail
lcov="${1:?usage: coverage-gate.sh <lcov file>}"
summary="${GITHUB_STEP_SUMMARY:-/dev/stdout}"
args=(--lcov "$lcov" --min "${MIN:-70}" --summary "$summary")
gate=false
if [ -z "${BASE:-}" ] || [ "$BASE" = 0000000000000000000000000000000000000000 ] || ! git cat-file -e "$BASE^{commit}" 2>/dev/null; then
  echo "No base commit to compare with: no changed lines to gate." | tee -a "$summary"
else
  args+=(--base "$BASE")
  gate=true
fi
if [ -n "${TOTAL_MIN:-}" ]; then
  args+=(--total-in "${TOTAL_IN:?TOTAL_MIN needs TOTAL_IN}" --min-total "$TOTAL_MIN")
  gate=true
fi
if [ "$gate" = false ]; then exit 0; fi
top="$(git rev-parse --show-toplevel)"
cargo run --quiet --locked --manifest-path "$top/tools/coverage-gate/Cargo.toml" -- "${args[@]}"
