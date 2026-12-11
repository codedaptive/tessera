# 0081. `files[]` only where an answer reads the bytes; a stale C1 or C2 file gives `stale`

- Date of the decision: 2026-12-10
- Decided by: the designer, on Coord-tools' questions and Kong's (#24980; promised earlier in #24471).

## What changed in the spec

- Rule 57, Files and hashes: only an answer that reads a file's bytes carries `files`. An answer about a path not on
  disk carries its own `"hash": null` (rules 62 and 63) and no `files`.
- Rule 57, Completeness: a Part A, B or C answer that names a file still stale after the time bound gives completeness
  `stale`, with `staleFiles` from the files it used, as C3 does.

## Why

- Rule 57's "Files and hashes" bullet already said a stale file gives `stale`, while its Completeness bullet allowed a
  completeness only from an incomplete index. The two contradicted each other for C1 and C2.
