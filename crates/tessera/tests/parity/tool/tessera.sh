#!/bin/sh
# The Tessera adapter validates the selected build before doing work, then delegates bounded botlink calls and
# lifecycle polling to Node. Its sandbox environment keeps the parity run away from the machine's live state.
set -u
[ "${1:-}" = db-name ] && { echo tessera.db; exit 0; }
if [ -z "${TESSERA_BIN:-}" ] || [ ! -f "$TESSERA_BIN" ] || [ ! -x "$TESSERA_BIN" ]; then
  echo "tessera: not built" >&2
  exit 3
fi
: "${PARITY_HOME:?set PARITY_HOME to a sandbox HOME}"
: "${PARITY_STATE:?set PARITY_STATE to an absolute state dir}"
here=$(cd "$(dirname "$0")" && pwd)
exec env HOME="$PARITY_HOME" CODEGRAPH_STATE_DIR="$PARITY_STATE" NO_COLOR=1 CODEGRAPH_TELEMETRY=0 \
  DO_NOT_TRACK=1 CODEGRAPH_NO_UPDATE_CHECK=1 ${PARITY_IDLE_MS:+CODEGRAPH_PROJECT_IDLE_TIMEOUT_MS=$PARITY_IDLE_MS} \
  node "$here/tessera_run.mjs" "$@"
