# 0011. All work flows through the Moot Kits; no side doors

- Date of the decision: 2026-11-04
- Decided by: Bob
- Formerly RULINGS.md R-12 and R-13

## What changed in the spec

- `MISSION-tessera-2026-10-30.md`, "What it's built from", item 2: all work in a Kit's domain goes through that Kit's public surface; no side doors; no `rusqlite` in production code; a workaround stays inside the Kit's API.
- `MISSION-tessera-2026-10-30.md`, "What it must match", item 1: what must match is the fork's answers and behaviour, not its mechanisms.

## Why

Tessera is built on the Moot Kits so that it shares one tested foundation with Moot and ports to Swift with it. A side door is a second foundation that nobody tested. The gaps that had led to side doors were misreadings of the Kit, not gaps in it.

## Consequences

- The store was reworked onto PersistenceKit, and `rusqlite` became a dev-dependency.
- A fork mechanism the Kit lacks (a standalone WAL checkpoint, a per-connection pragma) is not rebuilt; the store gets the same answer through the Kit's surface.
- A claimed Kit gap names the answer at stake (the tool, the input, the fork's output), not a missing mechanism.
- Not chosen: narrow `rusqlite` side doors, one file each; asking Moot for per-connection pragmas or a standalone checkpoint.
