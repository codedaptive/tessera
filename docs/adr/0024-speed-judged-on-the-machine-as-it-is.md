# 0024. The speed measure is judged on the machine as it is

- Date of the decision: 2026-11-21
- Decided by: Bob
- Formerly RULINGS.md R-34

## What changed in the spec

- `MISSION-tessera-2026-10-30.md`, "Done", item 4: no quiet-machine run; the bar is the fork's wall time in the same counted run; load, CPU and peak memory are written beside each wall time; no load threshold gates a run.

## Why

The machine runs under heavy load, and the fork's wall time moves with that load far more than Tessera's. Bob: a quiet run "isn't needed and it is ceremony". The counted runs already time both tools back to back.

## Consequences

- Nothing waits for a quiet window.
- A wall time is read with the load written beside it.
