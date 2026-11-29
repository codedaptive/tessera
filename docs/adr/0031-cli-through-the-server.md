# 0031. The command line goes through the server, with no in-process fallback

- Date of the decision: 2026-11-28
- Decided by: the designer, from MISSION Done item 7, server spec rules 9 and 22, and the install spec, while Bob was away

## What changed in the spec

- `SPEC-codegraph-server-2026-10-30.md`, new section "The command line through the server", rules 39 to 44: how each command reaches the server, how index writes reach the builder, what `serve --mcp` does when the server is down, what `CODEGRAPH_NO_DAEMON` does, what a state directory that cannot be named does, and how a command fails when no server can be had.

## Why

The server lane's preflight for Done item 7 (Orc #17734, from server #17732) found five points no document settled:
- `index`, `sync` and `init` build in process;
- `status`, `context`, `cycles`, `affected`, `checkpoint` and the prompt hook print from CLI-only code;
- `CODEGRAPH_NO_DAEMON` selects a direct mode that opens indexes itself;
- a state directory that cannot be named falls back to direct serving;
- `serve --mcp` opens indexes in process when it cannot reach the server.

Each rule follows what the documents already require:
- Done item 7 says no command opens an index itself.
- Server spec rule 9 says the builder does every index write.
- Rule 22 says the `serve --mcp` fallback finds or starts the machine server.
- The install spec, item 6, says the bare binary works alone. So a command that finds no server starts one rather than refusing.
- MISSION "What it must match" keeps the fork's MCP tools. So the commands that no tool answers use control requests, which stay out of `tools/list`.

Where the documents are silent, the rule takes the reading that keeps old setups working and says what happened in plain words: `CODEGRAPH_NO_DAEMON` is ignored with a warning, a bad state directory exits 1, and the prompt hook stays silent rather than block a prompt.

## Consequences

- Direct mode and the in-process fallbacks are removed: `serve_direct`, the proxy's in-process serving, and `checkpoint --fresh`'s in-process sync under the writer lock.
- The builder accepts a sync of any root, so `codegraph/indexWrite` no longer answers `routed: false` for a root the builder does not hold.
- A command run with no server pays the server's start-up once; later commands find it running.
- Commands keep their output text and exit codes.
- Added the same day (server #17737, Orc #17739): rule 39 now says which commands send a tool call (those whose output is the tool's answer as given), and that each command answers from the index it picks today, so a command's answer does not change when it moves to the server.
- Most commands go by control request, because their output is the tool's answer in another form, with the server running today's renderer.
- The server takes the command's choice of index along with each request.
