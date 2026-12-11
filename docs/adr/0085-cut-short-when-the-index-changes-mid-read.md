# 0085. `cut-short` covers an index that changed during the read

- Date of the decision: 2026-12-10
- Decided by: the designer, on Orc-Ting's question from Coord-tools (#25491, #25488), while Bob was away.

## What changed in the spec

- Rule 46, `cut-short`: also when the index changed while the answer was being read and the answer stopped at the rows
  it had read from one state (rule 54). The detail says that the index changed during the read.

## Why

- The code already gave `cut-short` in that case, and correctly; the definition named only limits and depths.
