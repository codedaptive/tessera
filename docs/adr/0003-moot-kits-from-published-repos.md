# 0003. Moot code comes from the published Moot library repos

- Date of the decision: 2026-10-31
- Decided by: Bob
- Formerly RULINGS.md R-3

## What changed in the spec

- `MISSION-tessera-2026-10-30.md`, "What it's built from", item 2: PersistenceKit, QueueKit and CorpusKit come from the published Moot library repos, at their current release.

## Why

Moot is being rewritten, but its published interface has been stable across versions.

## Consequences

- Tessera builds against a release, which can be older than Moot's development branch.
- Not chosen: another product's pin of mootx01-ee; a pin of the in-progress moot repo.
- ADR 0020 changed the source to one pinned mootx01-ee commit until Moot publishes what Tessera uses.
