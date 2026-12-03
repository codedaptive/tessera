# 0050. A sync that writes no row records its revision without a mark

- Date of the decision: 2026-12-03
- Decided by: the designer, from server spec rules 52 and 56, while Bob was away

## What changed in the spec

- `SPEC-codegraph-server-2026-10-30.md`, rule 52, the bullet on a job that writes no row: the revision it may record is written in one write that sets no mark (rule 56).
- Rule 56, the bullet on writes before the mark: a change to the recorded revision is ruled out only in a job that writes or removes rows. A new bullet says a no-row job on a complete index records its revision in one write, with no mark and no new count, and why that loses nothing.

## Why

Kong's finding ylwmwslw#1 (sev 3), sent on by Orc-Tessera (#19776). ADR 0048 let a job that writes no row to a complete index record the revision it found while the count stays. Rule 56 still said a change to the recorded revision never comes before the mark, and the mark clears only in the write that raises the count. Read together, the revision record had to set a mark that nothing would ever clear. The contradiction came from ADR 0048, which allowed the record and did not exempt it.

- The revision ban in rule 56 is there for a job that records a new revision and then writes rows. Stopped between the two, the index would claim the new revision over the old rows, and the next job would see nothing to do. That case still never qualifies.
- A job that writes no row has already found that the rows match the revision it records. Stopped before the record, it leaves the last finished state. Stopped after it, it leaves the same rows under the revision they match. Neither loses anything the next job needs.
- Orc recommended exempting "a revision-only write that leaves every row as it was". That wording would also cover the first write of a job that goes on to write rows. The exemption is therefore tied to the job, a job that writes no row, not to the single write.

## Consequences

- No code is ordered by this change. The sync lane's no-row path on a complete index finishes no job (`JobMark`, `finish_sync`). If it records the revision, it does so without a mark, which the spec now allows.
