#!/bin/sh
# The Tessera adapter validates the selected build before doing work, then delegates bounded botlink and CLI calls
# and lifecycle polling to Node. Its sandbox environment keeps the parity run away from the machine's live state.
set -u
[ "${1:-}" = db-name ] && { echo tessera.db; exit 0; }
if [ -z "${TESSERA_BIN:-}" ] || [ ! -f "$TESSERA_BIN" ] || [ ! -x "$TESSERA_BIN" ]; then
  echo "tessera: not built" >&2
  exit 3
fi
case "${1:-}" in
  jobs|open-dbs) echo "tessera: skipped: not served: $1" >&2; exit 4 ;;
esac
: "${PARITY_HOME:?set PARITY_HOME to a sandbox HOME}"
: "${PARITY_STATE:?set PARITY_STATE to an absolute state dir}"
here=$(cd "$(dirname "$0")" && pwd)
# The builder reads its exit grace once at its start, from the env of the call that starts the server
# (crates/builder-process/src/builder_process/builder_process_options_new.rs:60): 0 lets it exit at stop instead of
# after its 30 s grace. It matters to the server-driven runs whose server starts a builder; `init` starts none, so it
# is inert there.
exec env HOME="$PARITY_HOME" CODEGRAPH_STATE_DIR="$PARITY_STATE" NO_COLOR=1 CODEGRAPH_TELEMETRY=0 \
  DO_NOT_TRACK=1 CODEGRAPH_NO_UPDATE_CHECK=1 CODEGRAPH_BUILDER_EXIT_GRACE_MS=0 node "$here/tessera_run.mjs" "$@"
