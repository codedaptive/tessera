#!/bin/sh
# A drive's Rust step, run once as its own ccjin check so it leaves a receipt (under validation/jin/).
#
#   sh crates/tessera/tests/parity/bin/rust-step.sh <name> <check-id> <log>
#
# From the repo root it runs `ccjin run --live <check-id>` with CARGO_TARGET_DIR unset and the caller's exported
# environment otherwise passed through (the step reads its evidence and verdict paths from it), its stdout and stderr
# to <log>. A command check whose filter matched no test still exits 0, so the step's summary line, a line starting
# `<name>: judged`, is the proof it ran.
#
# Exit codes: 0 the step ran and printed its summary line; 1 the step failed, or printed no summary line (either way
# a line naming <log> and the log's last 20 lines go to stderr); 2 a usage error.
set -u
[ $# -eq 3 ] || { echo 'usage: bin/rust-step.sh <name> <check-id> <log>' >&2; exit 2; }
name=$1
check=$2
log=$3
PARITY_DIR=$(cd "$(dirname "$0")/.." && pwd)
REPO_ROOT=$(cd "$PARITY_DIR/../../../.." && pwd)

(cd "$REPO_ROOT" && env -u CARGO_TARGET_DIR ccjin run --live "$check") >"$log" 2>&1 || {
  echo "$name: the Rust step failed; see $log" >&2; tail -20 "$log" >&2; exit 1; }
grep -q "^$name: judged" "$log" || {
  echo "$name: the Rust step did not run; see $log" >&2; tail -20 "$log" >&2; exit 1; }
exit 0
