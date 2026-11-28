# 0012. The builder queue's done rows are cleaned only through QueueKit

- Date of the decision: 2026-11-04
- Decided by: Bob
- Formerly RULINGS.md R-14

## What changed in the spec

- `SPEC-codegraph-server-2026-10-30.md`, "Maintenance", rule 17, first step: one cleanup function, which deletes done rows only through QueueKit's own call and otherwise deletes nothing.

## Why

QueueKit had no call that deletes done rows, and the cleanup was not needed for a while. A seam put in place then makes taking the Kit's call a one-function change.

## Consequences

- Done rows accumulate until the function is wired to the Kit's call. No caller changes when it is.
- The deletion that went behind the Kit's API was removed.
- Not chosen: an exception to "no side doors" for the cleanup; discarding and recreating the queue file.
