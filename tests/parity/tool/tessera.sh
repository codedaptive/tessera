#!/bin/sh
# The `tessera` side of the tool adapter (tool/tool.sh). Tessera has no binary yet, so every verb answers the same
# defined way: "tessera: not built" on stderr and exit 3 (tool/tool.sh's "tool not built" code), which
# bin/run-harness.sh and the scenarios report and stop on. When Tessera builds, this file maps each verb to it.
echo "tessera: not built" >&2
exit 3
