# 0046. botlink fails on stdout; `serve --mcp` still lists its tools with no server

- Date of the decision: 2026-12-02
- Decided by: the designer, from server spec rules 23, 39 and 41 to 44, while Bob was away

## What changed in the spec

- `SPEC-codegraph-server-2026-10-30.md`, rule 23: two new bullets.
  - `botlink` writes nothing on stderr, and a failure is `{"ok":false,"error":"<why>"}` on stdout with exit 1. This includes a state directory that cannot be named and a server it can neither reach nor start.
  - With no socket or URL given, it finds or starts the machine server as every command does. A socket or URL given to it is only reached, never started.
- Rule 41: "each call" now reads "each tool call". Requests that read no index (`initialize`, `ping`, `tools/list`) are still answered while no server can be had.
- Rule 44 names `botlink` as a second exception, pointing to rule 23.

## Why

The server lane's squashes ykvywzpp and qunsxskp moved `botlink` and `serve --mcp` onto the machine server (server #19017, Orc #19018). Building them showed two places where the spec's text pulled two ways.

- Rule 23 says `botlink` writes JSON on stdout only. Rules 42 to 44, written later for every command, say a failure goes to stderr. The narrower rule wins: `botlink` exists for agents that read one JSON reply, and a reason on stderr would reach none of them. The spec now says so in both places.
- Rule 41 says each call gets an error when no server can be had. In this spec a call is a tool call (rules 6 and 16). Answering `initialize` and `tools/list` needs no index, so rule 41's promise holds, and the session sees its tools and learns why each call fails. Refusing those too would leave the session with no tools and no reason.

## Consequences

- The server lane reports that its squashes already behave this way (its squash-doc-wording report, server #19017), so no new work is ordered.
- The 6-second wait for the HTTP port record, and the control method that carries a command's choice of index, belong in `docs/lanes/server.md`, not in the spec.
