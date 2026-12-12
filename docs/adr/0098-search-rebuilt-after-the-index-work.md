# 0098. A stale search index is rebuilt after the job's index work

- Date of the decision: 2026-12-11
- Decided by: the designer, while Bob was away, on Coord-sync's question (#25922).
- Amends: 0084.

## What changed in the spec

- Rule 56: a search index whose stamp does not match is rebuilt by the next job on the index after that job's index
  work, from the index's rows, and stamped before the job finishes. It was "rebuilt at the next open".

## Why

- The rebuild ran when the job opened, ahead of its index work, so a stale search index delayed every catch-up by a
  full rebuild before any file was read.
- What rule 56 protects is unchanged: a job still finishes only after its search index holds its rows and carries its
  stamp, and a mismatched search index is still never read meanwhile.
