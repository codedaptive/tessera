# 0094. Comment spans for Xiu (accepted, not built)

- Date of the decision: 2026-12-11
- Decided by: Bob, via creator #25768: Xiu will strip comments across a codebase and needs comment spans. Spec text by
  the designer while Bob was away.
- Status: accepted, not built.

## What changed in the spec

- New rule 66: `comments <file>` (D1) answers each comment in the file with its byte span, its lines, its `kind`
  (`line`, `block` or `doc`), and whether it is a `directive` (read by a program) or part of the `licence_header`.
  It follows rule 57 as the other Xiu answers do. No lane builds it until an order names it.

## Why

- Stripping comments by text would cut into strings and miss what a parser knows; Ting already parses every file, so
  it can give the exact spans.
- Directives and licence headers are what a strip must keep. The answer marks them so Xiu does not guess.
- A Python docstring is a string, not a comment, so it is not listed.

## Open

- The contract Xiu reads, `~/dev_docs/forge-design/charters/xiu/SPEC-ting-xiu.md`, has Parts A to C. Adding Part D
  there is its owner's change; this spec rule is Ting's side.
