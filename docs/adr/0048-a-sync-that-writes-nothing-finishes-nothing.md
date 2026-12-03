# 0048. A sync that writes nothing finishes nothing; which writes may come before the mark

- Date of the decision: 2026-12-03
- Decided by: the designer, from server spec rules 52 and 56, while Bob was away

## What changed in the spec

- `SPEC-codegraph-server-2026-10-30.md`, rule 52: a new bullet.
  - A job that writes no row to a complete index has nothing to finish, so the count stays. It may still record the revision it found.
  - A job run on an index that is not complete finishes it even with no row, so the count rises and the mark is cleared.
- Rule 56: a new bullet on which writes may come before the incomplete mark.
  - A write may come first only if a job stopped right after it would leave the index at its last finished state, with nothing the next job needs lost.
  - A row written or removed, or a change to the recorded revision, never qualifies.

## Why

The sync lane asked about both cases (sync #19573, Kong's sev 1 boundary on sync-freshness).

- Rule 52 said the count rises with each job the builder finishes, which read as though a sync that changes nothing still counts. The state exists so an answer can name what it read (rule 53), and two answers that name the same state read the same rows (rule 54). A sync that writes no row leaves the rows as they were, so the state it would name is the one already named. Raising the count there would name a new state for unchanged rows, and it would move the store's revision and restamp the search sidecar on every idle sync. Rule 56 already allows a job to leave the index "at its last finished state". The new bullet says that a no-row job on a complete index does exactly that.
- An index that is not complete is different: the sync that brings it up to date is the job that finishes it, rows or no rows. Without a finish, the mark would never clear and its answers would give `incomplete-index` for good.
- Rule 56 said the mark comes with a job's first write, and an earlier answer to the sync lane (#19103) said no later than its first row commit. Some writes come before any row: flags that say work is due, snapshots kept to notice a change, and the git state's start. What matters is what a job stopped there leaves behind, so the rule now says that.

## Consequences

- The sync lane's code already finishes no job for a no-row sync on a complete index, and finishes one on an index that is not complete (`JobMark`, `finish_sync`). No new work is ordered for that.
- The sync lane checks each write it makes before the mark against the new rule 56 bullet. That includes the module-config snapshot written before the first reopen, and the git state's start on a sync that is not whole-tree.
