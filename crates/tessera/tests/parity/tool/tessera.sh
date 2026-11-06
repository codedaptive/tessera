#!/bin/sh
# The `tessera` side of the tool adapter (tool/tool.sh). Tessera has no binary yet, so every verb but db-name answers
# the same defined way: "tessera: not built" on stderr and exit 3 (tool/tool.sh's "tool not built" code), which
# bin/run-harness.sh and the scenarios report and stop on. When Tessera builds, this file maps each verb to it.
# db-name needs no build: Tessera's index file is <repo>/.codegraph/tessera.db (docs/lanes/store.md).
[ "${1:-}" = db-name ] && { echo tessera.db; exit 0; }
echo "tessera: not built" >&2
exit 3
