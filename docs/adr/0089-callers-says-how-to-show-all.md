# 0089. A cut `callers` list says how to show all

- Date of the decision: 2026-12-11
- Decided by: the designer, on Coord-tools' wording (#25886), while Bob was away. From Grok Bot's finding 3 (creator
  #25846), which Bob put on the list.

## What changed in the spec

- Rule 46, `cut-short`: when `callers` stops at its limit, its `Showing N of M callers` line names the way to see the
  rest. Over MCP, `pass limit: M to show all.` when M is 100 or less, and `pass limit: 100 for the most (the CLI
  --limit M shows all).` when it is more. The CLI says `pass --limit M to show all.` The callees line is unchanged.

## Why

- An outside agent saw `20 of 36` and had no way to tell from the answer how to get the other 16.
- The MCP tool's limit is clamped to 1–100 (`handle_callers_noting.rs:55`), so above 100 no MCP limit shows all; the
  line says so and names the CLI, which has no cap.
