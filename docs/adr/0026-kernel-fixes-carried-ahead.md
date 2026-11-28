# 0026. A fix sent upstream may be carried in `kernel/` until upstream merges it

- Date of the decision: 2026-11-27
- Decided by: Bob, through the designer
- Not in RULINGS.md; the decision was first recorded in `docs/KERNEL.md`
- Superseded by 0027 (2026-11-28)

## What changed in the spec

- `MISSION-tessera-2026-10-30.md`, "What it's built from", item 1: the kernel is used as upstream has it, and a fix team-codegraph has sent upstream may be carried in `kernel/`, exactly as written, until upstream merges it.
- `MISSION-tessera-2026-10-30.md`, "Done", item 1: the fork's kernel fixes reach `kernel/` by upstream's merge or by being carried ahead.

## Why

The first fix carried makes UTF-16 column lookup linear on long single-line files. Without it a cold index stalled on minified JavaScript, and the cold index is the speed measure of Done.

## Consequences

- `kernel/` is no longer upstream byte for byte. `docs/KERNEL.md` lists each fix carried.
- A carried fix is dropped at the first subtree pull after upstream merges it.
- Two more fixes are to follow from team-codegraph: a Rust owner-scope fix and a Swift enum-case fix.
