# 0006. Moot Kit problems are listed and worked around, not patched

- Date of the decision: 2026-10-31
- Decided by: Bob
- Formerly RULINGS.md R-6

## What changed in the spec

- `MISSION-tessera-2026-10-30.md`, "What it's built from", item 2: a Kit problem goes in `docs/MOOT-KIT-ISSUES.md` with its workaround, and the list is rechecked at each new Moot release.

## Why

Moot has many updates coming. Patching a library in the middle of a rewrite is wasted work.

## Consequences

- `docs/MOOT-KIT-ISSUES.md` is the list. A fixed problem is closed and its workaround removed.
- Not chosen: patching the published library ourselves; filing requests and waiting on them.
