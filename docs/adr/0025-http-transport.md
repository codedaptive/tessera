# 0025. Sessions reach the one server over MCP streamable HTTP; the stdio relay is the fallback

- Date of the decision: 2026-11-23
- Decided by: Bob
- Formerly RULINGS.md R-35

## What changed in the spec

- `SPEC-codegraph-server-2026-10-30.md`, "Transport", rules 20 to 22, added, and the "Launch settings" heading: the settings travel as headers over HTTP and as flags on `serve --mcp`.
- `SPEC-install-2026-11-18.md`, items 9 and 12: install writes the HTTP entry first, registers the login service that keeps the server running, and uninstall removes it.

## Why

One process per session, kept only to pass messages, costs the machine more than the server itself: about 205 processes and 3.9 GB for 102 sessions under the relay design.

## Consequences

- `serve --mcp` stays, as one process, for clients without HTTP and for when the server is down.
- The README and install describe HTTP first.
- Not chosen: the stdio relay as the primary path; a relay made of a launcher plus a child.
