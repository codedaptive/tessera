# 0029. What Tessera must match is narrowed to the core answers

- Date of the decision: 2026-11-28
- Decided by: Bob (Tessera's charter, settled 2026-11-24; applied to Done in 0028)

## What changed in the spec

- `MISSION-tessera-2026-10-30.md`, "What it must match", item 1:
  - Tessera still serves the fork's MCP tools and CLI commands.
  - On the core answers (where a name is defined, what calls it, what it calls, and what a change reaches), Tessera gives the same results as the fork or better.
  - What the fork does beyond them, its output text included, is no longer a requirement.
  - "The fork's code decides behaviour" now holds on the core answers, unless a check for correct answers shows Tessera's answer is better.

## Why

Tessera's charter (`~/dev_docs/forge-design/charters/CHARTER-ting.md`, "What is always true", item 6) makes CodeGraph the validation test for the core answers only. Its draft notes say the mission's demand for the same output text needed the same narrowing. 0028 narrowed Done, but "What it must match" still asked for the same output text, so the two sections disagreed (Kong, 2026-11-28).

## Consequences

- MISSION's two sections agree: Done item 1 and "What it must match" item 1 judge the same core answers.
- A difference in output text alone is no longer a defect to fix.
