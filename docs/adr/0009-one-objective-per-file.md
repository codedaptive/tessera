# 0009. A file does one discrete thing, at about 150 lines of code

- Date of the decision: 2026-11-03
- Decided by: Bob
- Formerly RULINGS.md R-10

## What changed in the spec

- `CHARTER-small-code-files-2026-10-30.md`, "Size limit": one objective per file; about 150 lines of code as a rough ceiling and not a gate; comments and blank lines not counted; the count taken after default rustfmt; a wrapped statement counted once; no line count in a gate; an older file split when it is next changed.

## Why

The charter exists so that a maintainer reads a whole discrete thing in one pass. The count is a proxy for that. It is judged at review and not enforced by a gate.

## Consequences

- The reviewer judges the objective: code packed onto long lines fails even under the count.
- Not chosen: physical lines as written, which rewards packing; rustfmt's raw count with comments; comments included; a line count in the push gate.
