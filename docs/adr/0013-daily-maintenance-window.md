# 0013. The server runs a daily maintenance window

- Date of the decision: 2026-11-04
- Decided by: Bob
- Formerly RULINGS.md R-15

## What changed in the spec

- `SPEC-codegraph-server-2026-10-30.md`, "Maintenance", rules 15 to 18, added: when the window falls due, that it runs through the builder at the lowest priority, the work in order, and the record it leaves.

## Why

The server is the one process that is up whenever the machine is in use. Doing upkeep ahead of need keeps the first call of the day fast and the disk tidy.

## Consequences

- Each window leaves a record in the state directory. Tool answers do not show it before parity.
- Not chosen: a wall-clock nightly time, which a sleeping laptop never runs; maintenance at normal builder priority; a line in status now, which would break the comparison with the fork; waiting until after parity.
