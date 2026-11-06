#!/bin/sh
# The tool adapter: one command-line interface over either tool, so a query or scenario script names a tool and
# never its internals (docs/MISSION "Done" 2: "the same script runs against both tools").
#
#   tool/tool.sh <fork|tessera> <verb> [args...]
#
# Verbs:
#   version                     one line naming the tool and its build
#   db-name                     the file name of the tool's index database in <repo>/.codegraph/ (the fork's is
#                               codegraph.db, Tessera's tessera.db); answered even when the tool is not built
#   index <dir>                 build the index of the repo at <dir> from nothing
#   sync <dir>                  bring the index of <dir> up to date with its working tree
#   query <dir> <tool> <args..> one CLI query in <dir>; <tool> is a neutral name (explore, node, search, callers,
#                               callees, impact, files, status, grep, blast, orphans, suspects, checkpoint)
#   cli <dir> <args...>         the tool's own CLI, unmapped (for a step no neutral verb covers)
#   call <dir> <name> <json>    one MCP tools/call (codegraph_explore, codegraph_status, ...) through `serve --mcp`
#                               started in <dir>; prints the answer text
#   jobs                        the index builder's jobs so far, in order: "<start|end> <kind> <root>[ <status>]"
#   open-dbs                    the index databases the machine server holds open, sorted, one per line
#   stop                        stop the machine server and the builder of this state dir
#
# Environment: PARITY_STATE (absolute state dir; one per run, never the live ~/.codegraph), PARITY_HOME (sandbox
# HOME), PARITY_FORK (fork only: the built checkout); optional PARITY_IDLE_MS (how long an unused database stays
# open) and PARITY_COLD_BUILD_DELAY_MS (holds each cold build open that long, so a queue can be observed).
#
# Exit codes: the verb's own (cli: the CLI's; call: 0 answered, 1 answered with an error, 2 no answer);
# 2 for a usage error; 3 when the tool is not built (the tessera side, today, for every verb but db-name).
set -u
here=$(cd "$(dirname "$0")" && pwd)
case "${1:-}" in
  fork) shift; exec sh "$here/fork.sh" "$@" ;;
  tessera) shift; exec sh "$here/tessera.sh" "$@" ;;
  *) echo "usage: tool/tool.sh <fork|tessera> <verb> [args...]" >&2; exit 2 ;;
esac
