# 0019. Tessera's slop measures are a crate another tool can link; the merged receipt is Temperare's

- Date of the decision: 2026-11-16
- Decided by: Bob
- Formerly RULINGS.md R-28

## What changed in the spec

- `SPEC-slop-receipt-2026-11-02.md`, second paragraph: the merged receipt is Temperare's, a superset of Tessera's report.
- `SPEC-slop-receipt-2026-11-02.md`, "What Tessera adds": the measures crate, what `ts slop` adds from the graph, and that `make slop-check` merges no linter output.
- `SPEC-slop-receipt-2026-11-02.md`, "Tessera's part of the receipt" and "The bound": which fields are Tessera's and which Temperare adds.

## Why

Both tools must run on their own. Temperare builds on Tessera's measures instead of repeating them, and a small crate lets it do so when Tessera is not installed.

## Consequences

- The measures crate reads source files and needs no index, server or Tessera state.
- Not chosen: Tessera merging the linters' output into the receipt; Temperare building its own copy of the measures.
