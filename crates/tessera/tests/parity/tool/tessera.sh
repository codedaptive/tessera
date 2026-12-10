#!/bin/sh
# The Tessera adapter validates the selected build before doing work, then delegates bounded botlink and CLI calls
# and lifecycle polling to Node. Its sandbox environment keeps the parity run away from the machine's live state.
set -u
# The index database and its folder (the db-name and index-folder verbs) are answered without running a build.
# Pre-0.2.0 bridge for db-name: the name is store's DATABASE_FILENAME, compiled into the binary, and no ccting product
# code names ccting.db before the 0.2.0 batch; so a built TESSERA_BIN whose bytes lack `ccting.db` is a pre-0.2.0
# build and answers tessera.db, and any other (a 0.2.0 build, or none) answers ccting.db. The binary is only read.
case "${1:-}" in
  db-name)
    if [ -f "${TESSERA_BIN:-}" ] && [ -x "$TESSERA_BIN" ] && ! LC_ALL=C grep -aqF ccting.db "$TESSERA_BIN"; then
      echo tessera.db
    else
      echo ccting.db
    fi
    exit 0 ;;
  index-folder) echo .ccting; exit 0 ;;
esac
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
# (crates/builder-process/src/builder_process/builder_process_options_new.rs:73): 0 lets it exit at stop instead of
# after its 30 s grace. It matters to the server-driven runs whose server starts a builder; `init` starts none, so it
# is inert there. Pre-0.2.0 bridge: every CCTING_ variable is also set under its CODEGRAPH_ name, which Tessera on
# this tree still reads for the settings it has (not telemetry or the update check).
# XDG_CONFIG_HOME puts Ting's config, the tokens-saved off switch in it included, under the sandbox HOME.
# CODETEAM_SESSION is removed: it would turn the tokens-saved line on and name the session in Ting's savings record
# (server spec rules 24, 27, 28 and 30). So is CCTING_TOKENS_SAVED, which would turn the line on (rule 27).
exec env -u CODETEAM_SESSION -u CCTING_TOKENS_SAVED HOME="$PARITY_HOME" XDG_CONFIG_HOME="$PARITY_HOME/.config" NO_COLOR=1 DO_NOT_TRACK=1 \
  CCTING_STATE_DIR="$PARITY_STATE" CCTING_TELEMETRY=0 CCTING_NO_UPDATE_CHECK=1 CCTING_BUILDER_EXIT_GRACE_MS=0 \
  CODEGRAPH_STATE_DIR="$PARITY_STATE" CODEGRAPH_TELEMETRY=0 CODEGRAPH_NO_UPDATE_CHECK=1 \
  CODEGRAPH_BUILDER_EXIT_GRACE_MS=0 node "$here/tessera_run.mjs" "$@"
