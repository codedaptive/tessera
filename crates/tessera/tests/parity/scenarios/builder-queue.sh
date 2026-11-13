#!/bin/sh
# Scenario: the builder queue (docs/SPEC 9-10; the fork's IB2 gate). Each cold build is held open for 6 s
# (PARITY_COLD_BUILD_DELAY_MS). Cold build X starts; cold build Y is queued behind it; then a sync of Z (an indexed
# corpus clone, edited) is sent while X runs. The sync must wait for X (a running job is not preempted) and end
# before Y starts (small syncs go ahead of cold builds). Both adapters hand PARITY_COLD_BUILD_DELAY_MS on to the
# builder as CODEGRAPH_BUILDER_COLD_BUILD_DELAY_MS; the hold takes effect only where the side's builder reads it.
#
#   scenarios/builder-queue.sh <fork|tessera> <scenario-dir>     (prints the transcript)
set -u
PARITY_DIR=$(cd "$(dirname "$0")/.." && pwd)
SIDE=$1; dir=$2
. "$PARITY_DIR/bin/lib.sh"
side_env "$dir"; require_tool; own_run "$dir" x y z; make_side_dirs || exit 1
export PARITY_COLD_BUILD_DELAY_MS=6000
step() { echo "== $1"; }

# small_repo <dest> <corpus-folder>: a one-commit git repo holding one corpus folder, never indexed.
small_repo() {
  mkdir "$1" && cp -R "$dir/z/$2/." "$1/" && git -C "$1" init --quiet && git -C "$1" add -A &&
    git -C "$1" -c user.name=parity -c user.email=parity@localhost commit --quiet -m "parity: $2"
}

clone_corpus "$dir/z" || exit 1
small_repo "$dir/x" packages/kits/QueueKit || exit 1
small_repo "$dir/y" packages/kits/WorkPacketKit || exit 1
z=$(cd "$dir/z" && pwd -P); x=$(cd "$dir/x" && pwd -P); y=$(cd "$dir/y" && pwd -P)

step "index Z"
index_or_stop "$z"
step "call Z (held from here on)"
answer_exit -q tool call "$z" codegraph_search "{\"query\":\"CodexMemoryStore\",\"limit\":1,\"projectPath\":\"$z\"}"

step "call X (no index: cold build X)"
answer_exit -q tool call "$x" codegraph_explore "{\"query\":\"QueueKit\",\"projectPath\":\"$x\"}"
echo "cold build X started: $(yes_no wait_until 90 job_line start cold-build "$x")"
xs=$(job_line start cold-build "$x")

step "call Y (no index: cold build Y, queued behind X)"
answer_exit -q tool call "$y" codegraph_explore "{\"query\":\"WorkPacket\",\"projectPath\":\"$y\"}"

step "edit Z, then a fresh status call on Z (a sync, sent while X runs)"
printf '\nfunc parityQueueSymbol() -> Int {\n    return 1\n}\n' \
  >>"$z/apps/mootx01/Sources/MootInstallerCore/CodexMemory.swift"
x_running() { ! tool jobs | grep -q "^end cold-build $x "; }
echo "X still running when the sync is sent: $(yes_no x_running)"
answer_exit -q tool call "$z" codegraph_status "{\"projectPath\":\"$z\",\"fresh\":true}"

step "wait for every job to end"
echo "cold build Y ended: $(yes_no wait_until 120 job_line end cold-build "$y" "$xs")"
xe=$(job_line end cold-build "$x" "$xs") || xe=""
ys=$(job_line start cold-build "$y" "$xs") || ys=""
zs=$(tool jobs | awk -v r="$z" -v a="$xs" 'NR > a && $1 == "start" && ($2 == "sync" || $2 == "watch-sync") && $3 == r { print NR; exit }')
ze=$(tool jobs | awk -v r="$z" -v a="$xs" 'NR > a && $1 == "end" && ($2 == "sync" || $2 == "watch-sync") && $3 == r { print NR; exit }')
echo "X ended: $(yes_no test -n "$xe")"
echo "a sync of Z ran after X started: $(yes_no test -n "$ze")"
echo "the sync of Z started after X ended: $(yes_no test -n "$zs" -a -n "$xe" -a "${zs:-0}" -gt "${xe:-0}")"
echo "the sync of Z ended before Y started: $(yes_no test -n "$ze" -a -n "$ys" -a "${ze:-0}" -lt "${ys:-0}")"
