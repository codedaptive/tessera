# 0063. The not-indexed counts come from the last whole-tree walk, folds included

- Date of the decision: 2026-12-07
- Decided by: the designer, from server spec rules 11 and 46, while Bob was away. Asked by Orc-Tessera (#20710) from
  sync's preflight for sync-not-indexed-counts (#20709).

## What changed in the spec

- `SPEC-codegraph-server-2026-10-30.md`, rule 46, `not-indexed`, two sub-bullets:
  - "a language Tessera does not parse" covers files discovery passes over for their extension (never stored) and
    files stored with no symbols because no extractor reads them, each file counted once;
  - the ignored and passed-over counts are those of the last walk of the whole tree (a cold build, a whole-tree sync,
    or a fold that walks the tree again), written in that pass's closing write, `0` when none; rows are counted live.

## Why

- A fold that walks the whole tree again is the catch-up rule 11 runs when a scope file changes, which is when the
  ignored count changes most. Leaving the counts to cold builds and whole-tree syncs would keep them stale exactly
  then. Sync's pick had folds leave them; this rule asks the fold's closing write to carry them.
- A file stored with no symbols is in the index, but a caller in it is as invisible as one in a file never stored.
  Both belong to the reason. Counting either once keeps the detail's number true.
- Writing `0` tells an index that measured none from one that never measured.

## Consequences

- Sync writes the two counts in the closing write of a cold build, a whole-tree sync and a whole-tree fold
  (`fold_stamp`).
- Between whole-tree walks the two counts can age: a file added in an unparsed language by an incremental sync is not
  counted until the next whole-tree walk.
