#!/bin/sh
# The comparer, run on two answer sets (folders of <tool>/<id>.txt): prints one entry per difference, by tool and
# query, and exits non-zero when there is any. Runs the Rust comparer through make, so the comparison is recorded.
#
#   crates/tessera/tests/parity/bin/compare.sh [LEFT] [RIGHT]
#
# LEFT defaults to the fork's MCP goldens (crates/tessera/tests/parity/golden/fork-mcp), RIGHT to PARITY_WORK/answers/tessera.
set -u
PARITY_DIR=$(cd "$(dirname "$0")/.." && pwd)
REPO_ROOT=$(cd "$PARITY_DIR/../../../.." && pwd)
. "$PARITY_DIR/harness.conf"
export CORPUS_COMMIT
# Report destinations and the binary identity must reach the recorded Rust step unchanged.
export PARITY_REPORT PARITY_BURNDOWN TESSERA_COMMIT
left=${1:-$PARITY_DIR/golden/fork-mcp}
right=${2:-$PARITY_WORK/answers/tessera}
for d in "$left" "$right"; do
  [ -d "$d" ] || { echo "compare: no answer set at $d" >&2; exit 2; }
done
PARITY_LEFT=$(cd "$left" && pwd) PARITY_RIGHT=$(cd "$right" && pwd) \
  make -C "$REPO_ROOT" --no-print-directory zone-test-one DIR=crates/tessera/tests/parity \
  ZONE_TEST_ONE_FLAGS="--timeout 900" CARGO_TEST_ARGS="harness_compare -- --ignored --nocapture"
