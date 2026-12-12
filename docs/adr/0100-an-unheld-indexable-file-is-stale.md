# 0100. A file the index should hold and does not is stale everywhere

- Date of the decision: 2026-12-11
- Decided by: the designer, from server spec rules 35, 53 and 57, while Bob was away. Asked by Coord-tools (#25981)
  on Kong's finding nxlmvxwv#10.

## What changed in the spec

- Rule 33: `stale: true` also covers a file of a kind Ting indexes that the index does not hold (rule 35). Every file
  an answer marks `stale: true` is in its `staleFiles` and gives its completeness `stale`.

## Why

- Rule 35 already answered such a file `stale: true`, but rule 33's definition named only a changed file and a file
  gone from disk, so the Xiu answers marked the file stale and still reported `Complete` with no `staleFiles` entry.
  An answer that marks a file stale and calls itself complete contradicts itself.
- A test (`xiu_symbol.rs:177-179`) pinned the old reading; it changes with the code.
