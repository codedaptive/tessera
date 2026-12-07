# 0055. An index that records no revision

- Date of the decision: 2026-12-07
- Decided by: the designer, from server spec rule 53, on Kong's finding klzrokpt#32 sent by the orchestrator

## What changed in the spec

- `SPEC-codegraph-server-2026-10-30.md`, rule 53: a new bullet. A layer that records no revision, or an empty one, gives `no revision` in its `Index:` line and `"revision": null` in JSON.

## Why

Rule 53 gave every answer's state a revision but did not say what fills that slot when an index has none recorded, for example outside version control or before its first job records one. The code already answers `no revision` in text (`index_state_line.rs`) and null in JSON (`index_state_json.rs`), and tests across the tools lane pin it. The spec now says what the code does.

## Consequences

- No new work is ordered: the code and its tests already match.
