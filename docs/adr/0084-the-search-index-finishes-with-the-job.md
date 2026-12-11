# 0084. The search index finishes with the job

- Date of the decision: 2026-12-10
- Decided by: the designer, on Coord-sync's question (#25472, gating 0.2.0), while Bob was away.

## What changed in the spec

- Rule 56: a job finishes (clears the mark, raises the count) only after its search index holds the job's rows, and
  the search index is stamped with the state it holds.
- A search index whose stamp does not match the index's state is never read beside it; text search falls back as it
  does when the search index cannot open, until the rebuild at the next open.
- A search index that fails to update does not hold the finish back; the job finishes with a warning.

## Why

- A cold build finished before the search index was stamped, and a sync's rows were visible before the search index
  held them, so one answer could read two states (rule 54).
- Holding the finish for a search index that keeps failing would leave a complete graph marked incomplete forever.
