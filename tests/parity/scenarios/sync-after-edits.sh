#!/bin/sh
# Scenario: sync after edits (docs/MISSION "Done" 2). A throwaway corpus clone is indexed, then edited three ways
# (a symbol added to an existing file, a new file, a file deleted); an explicit sync must show all three, and a
# later edit must be visible to a --fresh query without an explicit sync.
#
#   scenarios/sync-after-edits.sh <fork|tessera> <scenario-dir>     (prints the transcript; bin/run-harness.sh keeps it)
set -u
PARITY_DIR=$(cd "$(dirname "$0")/.." && pwd)
SIDE=$1; dir=$2
. "$PARITY_DIR/bin/lib.sh"
side_env "$dir"; require_tool; own_run "$dir" repo; make_side_dirs || exit 1
repo="$dir/repo"
clone_corpus "$repo" || exit 1
step() { echo "== $1"; }

step "index"
tool index "$repo" >/dev/null 2>&1; rc=$?; echo "exit $rc"
[ "$rc" = 0 ] || exit "$rc"

step "edit: add parityAddedSymbol to CodexMemory.swift, add parity_probe.rs, delete AgentPicker.swift"
printf '\nfunc parityAddedSymbol() -> String {\n    return "parity-added-marker"\n}\n' \
  >>"$repo/apps/mootx01/Sources/MootInstallerCore/CodexMemory.swift"
printf 'pub fn parity_probe_fn() -> u32 {\n    7\n}\n' >"$repo/apps/mootx01/rust/src/parity_probe.rs"
rm "$repo/apps/mootx01/Sources/MootInstallerCore/AgentPicker.swift"

step "checkpoint before sync"
tool query "$repo" checkpoint .

step "sync"
tool sync "$repo"; echo "exit $?"

step "search parityAddedSymbol"
tool query "$repo" search parityAddedSymbol
step "search parity_probe_fn"
tool query "$repo" search parity_probe_fn
step "files under MootInstallerCore matching AgentPicker (deleted)"
tool query "$repo" files --filter apps/mootx01/Sources/MootInstallerCore --pattern '**/AgentPicker*' --format flat
step "checkpoint after sync"
tool query "$repo" checkpoint .

step "edit: add parityLateSymbol, no explicit sync"
printf '\nfunc parityLateSymbol() -> Int {\n    return 42\n}\n' \
  >>"$repo/apps/mootx01/Sources/MootInstallerCore/CodexMemory.swift"
step "search parityLateSymbol --fresh"
tool query "$repo" search parityLateSymbol --fresh
step "status"
tool query "$repo" status .
