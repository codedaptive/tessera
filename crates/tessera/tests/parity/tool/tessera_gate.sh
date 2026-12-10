#!/bin/sh
# The Tessera adapter's scenario gate (tool/tool.sh routes jobs, open-dbs and call here). jobs and open-dbs are
# answered from the state dir, and an open-dbs role other than server or builder is refused, by
# tessera_scenario_main.mjs without starting Tessera; every call goes on to tool/tessera.sh unchanged.
set -u
if [ -z "${TESSERA_BIN:-}" ] || [ ! -f "$TESSERA_BIN" ] || [ ! -x "$TESSERA_BIN" ]; then
  echo "tessera: not built" >&2
  exit 3
fi
: "${PARITY_HOME:?set PARITY_HOME to a sandbox HOME}"
: "${PARITY_STATE:?set PARITY_STATE to an absolute state dir}"
here=$(cd "$(dirname "$0")" && pwd)
# Pre-0.2.0 bridge: every CCTING_ variable is also set under its CODEGRAPH_ name, which Tessera on this tree still reads
# for the settings it has (not telemetry or the update check). XDG_CONFIG_HOME and the missing CODETEAM_SESSION are
# tool/tessera.sh's.
env -u CODETEAM_SESSION HOME="$PARITY_HOME" XDG_CONFIG_HOME="$PARITY_HOME/.config" NO_COLOR=1 DO_NOT_TRACK=1 \
  CCTING_STATE_DIR="$PARITY_STATE" CCTING_TELEMETRY=0 CCTING_NO_UPDATE_CHECK=1 \
  CODEGRAPH_STATE_DIR="$PARITY_STATE" CODEGRAPH_TELEMETRY=0 CODEGRAPH_NO_UPDATE_CHECK=1 \
  node "$here/tessera_scenario_main.mjs" "$@"
code=$?
# 10: tessera_scenario_main.mjs leaves this verb to the adapter.
[ "$code" -eq 10 ] && exec sh "$here/tessera.sh" "$@"
exit "$code"
