# 0091. A call written through a type's name is a use of the type

- Date of the decision: 2026-12-11
- Decided by: Bob, via creator #25845 (Grok Bot's finding 1): "Count Type.member() as a use of Type". Spec text by the
  designer, asked by Orc-Ting (#25896).

## What changed in the spec

- New rule 65: when the resolver binds `Type.member()` (Swift), `Type::f()` (Rust) or `Class.method()` (Python), it
  records the fork's `calls` edge to the member and also a `references` edge from the calling symbol to the type, at
  the type name's position, with the call edge's confidence.
- `references` then lists the type's name there as a `use` place; `reachable`, `orphaned-by` and `orphans` count it.
- `Self::`, `self.`, `cls.` and calls on values add no edge.

## Why

- An outside agent asked `references HybridRecallEngine` on mootx01-ce and got only the definition, and `reachable`
  said `No uses found in the index`, while `HybridRecallEngine.rerank(...)` is called in a test and in
  `ReductionComposition.swift`. A wrong "unused" answer is the worst kind, and Xiu's renames and deletes build on this
  list.

## Against the fork

- The fork links only the member (Swift: members declared on the type get no type edge; Rust: `Limits::new()` links
  `new`, never `Limits`, fork test #2328). This is a deliberate difference, listed in parity's known differences.
