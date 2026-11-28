# 0001. Kernel-only differences do not fail parity

- Date of the decision: 2026-10-31
- Decided by: Bob
- Formerly RULINGS.md R-1

## What changed in the spec

- `MISSION-tessera-2026-10-30.md`, "Done", item 1: an answer that differs only because Tessera's kernel and the fork's kernel differ is a listed known difference, not a failure.
- The same item: Tessera replaces the fork only once the fork's kernel fixes behind those differences are in `kernel/`.

## Why

The aim is where both tools end up, which is upstream's kernel with the fixes merged, and not where the fork is stopped now. The mission requires upstream's kernel.

## Consequences

- Parity keeps a list of known differences, and a difference no row covers is a failure.
- Not chosen: failing parity on these differences; taking the fork's kernel instead of upstream's.
- ADR 0026 later gave the fixes a second way into `kernel/`: carried ahead of upstream's merge.
