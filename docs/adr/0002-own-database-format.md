# 0002. Tessera uses its own database format, built on PersistenceKit

- Date of the decision: 2026-10-31
- Decided by: Bob
- Formerly RULINGS.md R-2

## What changed in the spec

- `MISSION-tessera-2026-10-30.md`, "What it must match", item 3: the database is Tessera's own format on PersistenceKit. It need not read or write CodeGraph's index files, and what is compared is answers, not files.

## Why

The index files are disposable caches, and our own libraries make the Swift port and the Forge integration easier.

## Consequences

- The database is never compared byte for byte with the fork's.
- Not chosen: CodeGraph's schema through plain `rusqlite`, with PersistenceKit only for a sidecar file.
