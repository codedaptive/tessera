# 0052. The scope digest is recorded with the revision, by every index and layer

- Date of the decision: 2026-12-03
- Decided by: the designer, on the sync lane's preflight (sync #19818) backed by Orc-Tessera (#19820), while Bob was away

## What changed in the spec

- `SPEC-codegraph-server-2026-10-30.md`, rule 11, **Scope files**:
  - the rule holds for a folder's own index and for each layer alike;
  - each index and each layer records a digest of its scope files with its revision, in the same write, and a catch-up that finds the digest changed walks the tree again;
  - a scope file that version control reports when it changes, such as a nested `.gitignore`, may be left out of the digest.
- Rule 52: a job that writes no row to a complete index may record the revision it found with the scope digest, in one write with no mark. That write leaves the count and the rows as they were.
- Rule 56: a change to the scope digest is treated like a change to the revision. It never comes before the mark in a job that writes rows, and a no-row job records both in one write.

## Why

ADR 0051 required a catch-up to see a scope-file edit that version control does not report. The sync lane's preflight found three gaps.

- Detecting the edit needs a stored digest, but rule 52 let a no-row job change only the revision. Without the digest, every later catch-up would see the old digest and walk the tree again. The digest says what scope the rows match, as the revision says what commit they match, so it is written with the revision and kept to the same rule 56 limits.
- Layer catch-ups take their changes from version control too, so a layer misses a scope edit the same way. Each layer keeps its own digest.
- A digest of nested `.gitignore` files would need a tree walk. Those files are worktree files, and version control reports them when they are edited or untracked, so the existing fold already sees them.

The sync lane also noted that a catch-up that finds no version-control change already walks the whole tree. The gap is a catch-up that also has an unrelated change.

## Consequences

- The sync lane builds the digest as above, under the fix-forward for Kong's uquzztww#3. ADR 0051's citation of the fork's `src/index.ts:1314-1316` was wrong (that passage is about package.json workspaces) and is removed.
