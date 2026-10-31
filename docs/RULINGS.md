# Rulings

Bob's rulings, numbered, never renumbered. Each: question, answer, reason, what was not chosen.

## R-1. Kernel-only differences do not fail the parity test (Bob, 2026-10-31)
- Question: at the Done gate (MISSION:47), do answer differences caused only by the fork's kernel fixes not yet merged upstream count as parity failures?
- Answer: no. Each is listed as a known difference; Tessera replaces the fork only after those fixes are merged upstream and pulled into `kernel/`.
- Reason: aim at where both tools end up (upstream with the fixes merged), not at where the fork is stopped now; MISSION:32-36 requires upstream's kernel, unchanged.
- Not chosen: failing parity on them; taking the fork's kernel instead of upstream's.
