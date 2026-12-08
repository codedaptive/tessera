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

## Addendum (Orc-Tessera #20915, from sync #20913, same day)

- **Names with no extension.** A name with no extension (`Makefile`) or only a leading dot (`.env`) is not counted
  as passed over. The rule counts files passed over for their extension, and the fork's tally (Node's
  `path.extname`, ported in `tally_skip.rs`) gives these names none.
- **Layers.** When a layer's folder holds the whole tree, the layer's walk of that folder is a whole-tree walk, and
  the layer writes its own counts. Its scope files may differ from the base's (rule 11), and its own walk is the true
  count for the paths it answers for. A sparse folder's walk covers only the paths it holds, so its layer writes no
  counts. The base's whole-tree walk also covers the paths the sparse folder leaves to it (rule 3).
- **Readers.** An answer takes the counts from the topmost layer that wrote them, or else from the base.
- Sync's pick (always the base's) missed a full layer whose scope differs. Orc's (a layer writes its counts whenever
  it walks its whole folder) would undercount a sparse folder: its counts would leave out every path the base answers
  for.

## Addendum (Orc-Tessera #21008, from sync #21006, same day)

- **A sparse walk removes the layer's earlier counts.** A layer whose walk finds its folder sparse deletes its own
  counts in that walk's closing write, and a layer emptied for a rebuild loses them with its rows.
  - The counts are then absent, not `0`, so readers fall through to the base.
  - Otherwise a layer rebuilt sparse after a full walk would keep counts its folder no longer matches, and readers
    would take them as the topmost layer's.
- **A folder narrowed by sparse-checkout, with no walk, keeps its last counts.** The narrowing arrives as deletions.
  The counts still come from that folder's last whole-tree walk, and they age as the rule says any count does
  between such walks.

## Consequences

- Sync writes the two counts in the closing write of a cold build, a whole-tree sync and a whole-tree fold
  (`fold_stamp`).
- Between whole-tree walks the two counts can age: a file added in an unparsed language by an incremental sync is not
  counted until the next whole-tree walk.
