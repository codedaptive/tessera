#!/bin/sh
# The scenario judge, run on two scenario folders (<name>.txt transcripts): prints each scenario's verdict tally and
# the verdicts that are different, not run or missing, and exits non-zero when any is different or missing. Runs the
# Rust judge through `ccjin run --live tessera-parity-scenarios`, which records the judgement as a receipt under
# validation/jin/.
#
#   crates/tessera/tests/parity/bin/judge-scenarios.sh [LEFT] [RIGHT]
#
# LEFT defaults to the fork's golden scenarios (crates/tessera/tests/parity/golden/fork/scenarios), RIGHT to
# PARITY_WORK/answers/tessera/scenarios. PARITY_SIDE names the right side in the output (default tessera).
set -u
PARITY_DIR=$(cd "$(dirname "$0")/.." && pwd)
REPO_ROOT=$(cd "$PARITY_DIR/../../../.." && pwd)
. "$PARITY_DIR/harness.conf"
export PARITY_SIDE
left=${1:-$PARITY_DIR/golden/fork/scenarios}
right=${2:-$PARITY_WORK/answers/tessera/scenarios}
for d in "$left" "$right"; do
  [ -d "$d" ] || { echo "judge-scenarios: no scenarios folder at $d" >&2; exit 2; }
done
# Absolute before the cd: a relative LEFT or RIGHT names a folder from the caller's directory, not the repo root.
left_abs=$(cd "$left" && pwd); right_abs=$(cd "$right" && pwd)
# ccjin --live sends the step's output to stderr; 2>&1 keeps the verdict lines on this script's stdout.
(cd "$REPO_ROOT" && env -u CARGO_TARGET_DIR PARITY_SCENARIOS_LEFT="$left_abs" PARITY_SCENARIOS_RIGHT="$right_abs" \
  ccjin run --live tessera-parity-scenarios) 2>&1
