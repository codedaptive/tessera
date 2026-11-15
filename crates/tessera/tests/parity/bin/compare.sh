#!/bin/sh
# The comparer, run on two answer sets (folders of <tool>/<id>.txt): prints one entry per difference, by tool and
# query, and exits non-zero when there is any. Runs the Rust comparer through make, so the comparison is recorded.
#
#   crates/tessera/tests/parity/bin/compare.sh [LEFT] [RIGHT]
#
# LEFT defaults to the fork's MCP goldens (crates/tessera/tests/parity/golden/fork-mcp), RIGHT to PARITY_WORK/answers/tessera.
# With the default LEFT, PARITY_LEFT_CLI names the fork's CLI goldens (golden/fork): a row Tessera answers and the
# MCP set does not, that is a row the MCP set skips or a row of a CLI-only tool (cli_only.tsv), is compared with
# those; any other missing MCP answer stays a difference. An explicit LEFT is compared alone, so PARITY_LEFT_CLI is unset
# even when the caller's environment sets it.
# With PARITY_BURNDOWN set the run is counted: its row names TESSERA_COMMIT, and TESSERA_BIN must be a release build
# (require_release_bin, bin/lib.sh; the commit itself is not checked); otherwise compare exits 3 before the comparison.
set -u
PARITY_DIR=$(cd "$(dirname "$0")/.." && pwd)
REPO_ROOT=$(cd "$PARITY_DIR/../../../.." && pwd)
. "$PARITY_DIR/bin/lib.sh"
if [ -n "${PARITY_BURNDOWN:-}" ]; then require_release_bin compare || exit $?; fi
export CORPUS_COMMIT
# Report destinations and the binary identity must reach the recorded Rust step unchanged.
export PARITY_REPORT PARITY_BURNDOWN TESSERA_COMMIT
unset PARITY_LEFT_CLI
if [ -z "${1:-}" ]; then
  PARITY_LEFT_CLI=$PARITY_DIR/golden/fork
  export PARITY_LEFT_CLI
fi
left=${1:-$PARITY_DIR/golden/fork-mcp}
right=${2:-$PARITY_WORK/answers/tessera}
for d in "$left" "$right"; do
  [ -d "$d" ] || { echo "compare: no answer set at $d" >&2; exit 2; }
done
PARITY_LEFT=$(cd "$left" && pwd) PARITY_RIGHT=$(cd "$right" && pwd) \
  make -C "$REPO_ROOT" --no-print-directory zone-test-one DIR=crates/tessera/tests/parity GROUP=integration \
  ZONE_TEST_ONE_FLAGS="--timeout 900" CARGO_TEST_ARGS="harness_compare -- --ignored --nocapture"
