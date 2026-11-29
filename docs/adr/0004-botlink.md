# 0004. Tessera's MCP server gets botLink

- Date of the decision: 2026-10-31
- Decided by: Bob
- Formerly RULINGS.md R-4

## What changed in the spec

- `MISSION-tessera-2026-10-30.md`, "What it must match", item 1: botLink is one of our additions.
- `SPEC-codegraph-server-2026-10-30.md`, "botLink", rule 23: what `tessera botlink` is and how it behaves.

## Why

Cloud sandbox agents will do coding and design work. Such an agent cannot index a codebase itself, so it gains most from the graph tools. The agents that reach Moot through botLink reach Tessera the same way.

## Consequences

- An agent with no MCP connection gets the same tools, one process per operation.
- Not chosen: MCP clients only.
