# 0020. The Moot Kits are pinned to one mootx01-ee commit until Moot publishes

- Date of the decision: 2026-11-17
- Decided by: Bob
- Formerly RULINGS.md R-29

## What changed in the spec

- `MISSION-tessera-2026-10-30.md`, "What it's built from", item 2: until Moot publishes what Tessera uses, all the Kits come from one pinned mootx01-ee develop/1.1.x commit, a commit and never the branch.

## Why

Speed is a Done measure, and the code it needs (the bulk-write bracket, the page cache and temp store settings) existed only on that branch. Waiting for a release with no date would hold Done for nothing.

## Consequences

- The whole set moves together, because the Kits share PersistenceKit's types.
- The Kits return to the published repos when a release carries what Tessera uses.
- "No side doors" still holds under the pin.
- Not chosen: waiting for the release; following the branch instead of pinning one commit.
