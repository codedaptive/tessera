# 0088. Which commands and roots give the first-build note

- Date of the decision: 2026-12-11
- Decided by: the designer, from server spec rules 0, 39, 44 and 52 and ADR 0070, while Bob was away. Asked by
  Coord-server (#25614) from server-affected-held-build.
- Amends: 0083.

## What changed in the spec

- Rule 39's first-build bullet now says three things it had left to reading:
  - `prompt-hook` is outside it. The hook never answers `Ting not initialized`, so there is nothing to replace, and
    rule 44 keeps it silent.
  - The root is the one the command picks: a nested root whose first build is in progress gives the note, even under
    an indexed parent.
  - A first build is an index whose write count is 0 (rule 52) while a build holds it.

## Why

- Coord-server read the bullet these three ways and the code cites it. 0083's text left each one to inference.
- `prompt-hook` ends every failure path with no output and exit 0 (0070); a building note would be output the fork's
  hook never gives, inside a hook that runs on every prompt.
- A nested root is initialized and picked by the command (rule 39), so the parent's index is not the one asked.
- Every index 0.2 reads was built by 0.2 (rule 0: an index left by 0.1 is not read), so a write count of 0 under a
  held build means nothing has finished on it yet.
