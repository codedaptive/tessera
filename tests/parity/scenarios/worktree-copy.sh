#!/bin/sh
# Scenario: worktree copies (docs/SPEC 11-12). A corpus clone is indexed; a new worktree of it, with one file
# edited, gets its first MCP call. The worktree must get its own index copied from the sibling (no cold build),
# answer an unchanged symbol from it, and after a fresh call answer the edited file's new symbol too.
#
#   scenarios/worktree-copy.sh <fork|tessera> <scenario-dir>     (prints the transcript)
set -u
PARITY_DIR=$(cd "$(dirname "$0")/.." && pwd)
SIDE=$1; dir=$2
. "$PARITY_DIR/bin/lib.sh"
side_env "$dir"; require_tool; own_run "$dir" repo wt; make_side_dirs || exit 1
repo="$dir/repo"; wt="$dir/wt"
clone_corpus "$repo" || exit 1
db_name=$(tool db-name)
step() { echo "== $1"; }
# tool_job_ok <kind> <root>: a job of that kind on that root has ended ok.
tool_job_ok() { tool jobs | grep -qx "end $1 $2 ok"; }

step "index the main checkout"
tool index "$repo" >/dev/null 2>&1; rc=$?; echo "exit $rc"
[ "$rc" = 0 ] || exit "$rc"

step "add worktree wt (branch parity-wt) and edit CodexMemory.swift in it"
mkdir "$wt" || exit 1
git -C "$repo" worktree add --quiet -b parity-wt "$wt" HEAD; rc=$?; echo "exit $rc"
[ "$rc" = 0 ] || exit "$rc"
wt=$(cd "$wt" && pwd -P)
printf '\nfunc parityWorktreeSymbol() -> String {\n    return "parity-worktree-marker"\n}\n' \
  >>"$wt/apps/mootx01/Sources/MootInstallerCore/CodexMemory.swift"
echo "wt has an index before the first call: $(yes_no test -f "$wt/.codegraph/$db_name")"

step "first call in wt: search CodexMemoryStore (unchanged in wt)"
tool call "$wt" codegraph_search "{\"query\":\"CodexMemoryStore\",\"limit\":3,\"projectPath\":\"$wt\"}"
echo "exit $?"
echo "wt has an index after the first call: $(yes_no test -f "$wt/.codegraph/$db_name")"
echo "a copy (seed) of the sibling's index into wt ended ok: $(yes_no tool_job_ok seed "$wt")"
echo "a cold build of wt ran: $(yes_no job_line start cold-build "$wt")"

step "fresh status call in wt (waits for the catch-up)"
tool call "$wt" codegraph_status "{\"projectPath\":\"$wt\",\"fresh\":true}" >/dev/null; echo "exit $?"
echo "a catch-up of wt ended ok: $(yes_no wait_until 60 tool_job_ok catch-up "$wt")"

step "search parityWorktreeSymbol in wt"
tool call "$wt" codegraph_search "{\"query\":\"parityWorktreeSymbol\",\"limit\":3,\"projectPath\":\"$wt\"}"
echo "exit $?"
step "search parityWorktreeSymbol in the main checkout (must not see the worktree's edit)"
tool call "$repo" codegraph_search "{\"query\":\"parityWorktreeSymbol\",\"limit\":3,\"projectPath\":\"$repo\"}"
echo "exit $?"
