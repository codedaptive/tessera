#!/bin/sh
# The scenario judge, run on two scenario folders (<name>.txt transcripts): prints each scenario's verdict tally and
# the verdicts that are different, not run or missing, and exits non-zero when any is different or missing. Runs the
# Rust judge through make, so the judgement is recorded.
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
PARITY_SCENARIOS_LEFT=$(cd "$left" && pwd) PARITY_SCENARIOS_RIGHT=$(cd "$right" && pwd) \
  make -C "$REPO_ROOT" --no-print-directory zone-test-one DIR=crates/tessera/tests/parity GROUP=integration \
  ZONE_TEST_ONE_FLAGS="--timeout 900" CARGO_TEST_ARGS="harness_scenarios -- --ignored --nocapture"
