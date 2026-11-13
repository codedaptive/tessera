#!/bin/sh
# The Tessera adapter's scenario gate (tool/tool.sh routes jobs, open-dbs and call here). jobs and open-dbs are
# answered from the state dir, an open-dbs role other than server or builder is refused, and a fresh call is
# skipped, by tessera_scenario_main.mjs without starting Tessera; any other call goes on to tool/tessera.sh unchanged.
set -u
if [ -z "${TESSERA_BIN:-}" ] || [ ! -f "$TESSERA_BIN" ] || [ ! -x "$TESSERA_BIN" ]; then
  echo "tessera: not built" >&2
  exit 3
fi
: "${PARITY_HOME:?set PARITY_HOME to a sandbox HOME}"
: "${PARITY_STATE:?set PARITY_STATE to an absolute state dir}"
here=$(cd "$(dirname "$0")" && pwd)
env HOME="$PARITY_HOME" CODEGRAPH_STATE_DIR="$PARITY_STATE" NO_COLOR=1 CODEGRAPH_TELEMETRY=0 DO_NOT_TRACK=1 \
  CODEGRAPH_NO_UPDATE_CHECK=1 node "$here/tessera_scenario_main.mjs" "$@"
code=$?
# 10: tessera_scenario_main.mjs leaves this verb to the adapter.
[ "$code" -eq 10 ] && exec sh "$here/tessera.sh" "$@"
exit "$code"
