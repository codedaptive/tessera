# 0054. Where grep's state lines go on zero hits; an index no job has finished

- Date of the decision: 2026-12-07
- Decided by: the designer, from server spec rules 53 and 56, on questions from the orchestrator

## What changed in the spec

- `SPEC-codegraph-server-2026-10-30.md`, rule 53: a new bullet. When `grep` finds nothing, the CLI writes its `Stale:` and `Index:` lines to stderr, after the zero-hit note.
- Rule 56: the bullet on an index made before the rule now also covers an index that no job has finished. Neither has a count or a mark.

## Why

- Rule 53 did not say which stream the state lines use when the answer itself goes to stderr (server #18, orchestrator #19931). Stdout has always been empty on zero hits, and scripts depend on that. The partial sign already goes to stderr in the same case (`write_grep_answer.rs`), so the state lines follow it.
- Rule 56 named only an index made before the rule. An index whose first job never finished has no count and no mark either, and the code already treats it the same way (`index_completion.rs`). Kong's finding klzrokpt#31 asked for the spec to say so.

## Consequences

- The server lane's code already writes these lines to stderr after the note. No new work is ordered.
- The code already treats an index no job has finished like an index made before the rule. No new work is ordered.
