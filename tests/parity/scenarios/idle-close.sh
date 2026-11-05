#!/bin/sh
# Scenario: idle close (docs/SPEC 2). With the idle timeout at 2 s (PARITY_IDLE_MS; 10 minutes in use), a call
# opens the repo's database in the machine server; with no further call the server closes it; the next call
# opens it again.
#
#   scenarios/idle-close.sh <fork|tessera> <scenario-dir>     (prints the transcript)
set -u
PARITY_DIR=$(cd "$(dirname "$0")/.." && pwd)
SIDE=$1; dir=$2
. "$PARITY_DIR/bin/lib.sh"
side_env "$dir"; require_tool; own_run "$dir" repo; make_side_dirs || exit 1
export PARITY_IDLE_MS=2000
repo="$dir/repo"
clone_corpus "$repo" || exit 1
db="$(cd "$repo" && pwd -P)/.codegraph/$(tool db-name)"
step() { echo "== $1"; }
db_open() { tool open-dbs | grep -qx "$db"; }
db_closed() { ! db_open; }

step "index"
tool index "$repo" >/dev/null 2>&1; rc=$?; echo "exit $rc"
[ "$rc" = 0 ] || exit "$rc"

step "call: search CodexMemoryStore"
tool call "$repo" codegraph_search "{\"query\":\"CodexMemoryStore\",\"limit\":1,\"projectPath\":\"$repo\"}" >/dev/null
echo "exit $?"
echo "database open after the call: $(yes_no wait_until 10 db_open)"

step "no calls"
echo "database closed within 30 s: $(yes_no wait_until 30 db_closed)"

step "call again"
tool call "$repo" codegraph_search "{\"query\":\"CodexMemoryStore\",\"limit\":1,\"projectPath\":\"$repo\"}"
echo "exit $?"
echo "database open again: $(yes_no wait_until 10 db_open)"
