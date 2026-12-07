# 0058. `affected` lists its uncertain entries; a `--quiet` form keeps stdout to its entries

- Date of the decision: 2026-12-07
- Decided by: the designer, from server spec rules 39, 45, 49 and 53, on the server lane's questions sent by the
  orchestrator (#20140). Listed for Bob's review on his return.

## What changed in the spec

- `SPEC-codegraph-server-2026-10-30.md`, rule 49: a new bullet. `affected`'s JSON entries are plain paths, so the
  entries rule 49 marks are listed again in `"uncertainTests": ["<path>"]`, beside `affectedTests`. It is left out
  when no entry is marked.
- Rule 45: a new bullet. A `--quiet` form, which prints only its entries for a pipe, writes them alone on stdout.
  Its completeness line, its `Stale:` and `Index:` lines and its uncertain marks go to stderr.

## Why

- `affected --json` gives `affectedTests` as a list of strings, the fork's shape (`print_affected.rs`). Rule 39 keeps
  each command's output, and that list is what callers parse. Rule 49 asked for `"uncertainPath": true` on each
  entry, which a string cannot carry. A second list beside the first marks the same entries and leaves the first as
  it is.
- `--quiet` exists so the paths can be piped. Rules 45 and 53 say every answer says whether it is complete and names
  its state, and rule 49 marks uncertain entries. Writing those lines to stdout would break the pipe; dropping them
  would hide them. Stderr keeps both promises, as ADR 0054 did for `grep` with no hits.

## Consequences

- Server builds `uncertainTests` and the stderr lines for `--quiet`. Its pick of paths only, with nothing on
  stderr, is replaced.
