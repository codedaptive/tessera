# 0014. The reference is codegraph-hub 1.6.2-sm.12

- Date of the decision: 2026-11-04
- Decided by: Bob
- Formerly RULINGS.md R-18

## What changed in the spec

- `MISSION-tessera-2026-10-30.md`, "What it must match", item 1: the reference is codegraph-hub 1.6.2-sm.12, fork commit `4fdda779`; it moves only when that line changes; the CLI commands `cycles` and `implementations` join the surface Tessera must match.
- `MISSION-tessera-2026-10-30.md`, "Left out": hub-release is named with the rest.

## Why

The mission says Tessera matches the current TypeScript fork. The hub release is that fork, stable and installed. Measuring against the earlier commit would count parity with a fork nobody runs.

## Consequences

- Parity's fork pin and goldens are at that commit, and the fork's source is read at that commit.
- The fork's changes up to that commit were caught up lane by lane.
- Not chosen: finishing against the earlier commit and catching up afterwards; following the hub's tip as it moves.
