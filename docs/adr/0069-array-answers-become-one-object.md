# 0069. An answer whose fork JSON is a bare array gives one object, to carry its state

- Date of the decision: 2026-12-08
- Decided by: the designer, from server spec rules 39, 53, 55 and 56, while Bob was away. Asked by Orc-Tessera
  (#21620), from server's Done 15 verdict work (#21619, `server-verdict8`). Orc's and server's pick, with one change:
  `completeness` comes before `indexState`, as in rule 53's guidance object and `status`.

## What changed in the spec

- `SPEC-codegraph-server-2026-10-30.md`, rule 53, under its JSON bullet. An answer whose JSON the fork gives as a bare
  array (`ccting files -j`, `ccting search -j`) gives one object instead.
  - The array comes first, its entries unchanged, under a key that names them: `files` for `files`, `results` for
    `search`.
  - Then come the fields the freshness and absence rules add, in their order: `completeness` only from an incomplete
    index (rule 56), `indexState`, `folderRevision` when rule 55 gives it, and `staleFiles` when a file it used is
    stale.

## Why

- Rule 53 says every answer names its state, and in JSON that is a field, `indexState`. A bare array has no place for
  a field, so these two answers could not meet the rule as written. Server found it in its verdict work: `files -j`
  (`crates/cli-nav/src/nav_commands/listing/print_files_json.rs`:32-55) and `search -j`
  (`crates/cli-nav/src/nav_commands/query/print_query_json.rs`:9-16) print the fork's arrays.
- The preamble to rules 45-56 says they add lines and fields and change no entry. Moving the array under a key changes
  its container, not one entry. MISSION Done 1 does not compare JSON fields, and neither answer is a core answer.
- Putting the state on stderr, as rule 45's `--quiet` form does for text, was not taken. A JSON reader of stdout would
  not get `indexState`, and every other JSON answer is already one object with it.
- The field order is the one rule 53's guidance object and `status --json` already use (ADR 0067), so every JSON answer
  lists its state fields the same way.

## Consequences

- Server: `files -j` and `search -j` print the object. Any other answer whose fork JSON is a bare array takes the same
  form, keyed by what its entries are.
- A script that read the bare array reads the same entries under `files` or `results`.
- For Bob's review: this changes the top-level shape of two JSON answers from the fork's. `ccting` is not released, so
  no outside reader depends on them yet.
