# 0101. A unit's interface is generated from the index (accepted, not built)

- Date of the decision: 2026-12-11
- Decided by: Bob, via creator #26002: one written document per repo; a zone's interface promises are sections of
  its SPEC, with no hand-written INTERFACE files, and the public surface is generated from the code by Ting. Spec
  text by the designer while Bob was away.
- Status: accepted, not built. For after 1.0.0.

## What changed in the spec

- New rule 67: `ccting interface <unit>...` prints each public item of the named crates or packages with its
  signature, grouped by module; the uses other units make of each; public items no other unit uses, as candidates to
  narrow; each item's SPEC section when sections carry stable ids, plus items no section names and sections naming
  items that are gone. It names what it cannot see (macro- or build-script-made items). Its output is deterministic,
  and `--diff <base> <head>` gives the interface change between two revisions.

## Why

- A hand-written INTERFACE file drifts from the code. Names and signatures are facts the index already holds, so they
  are generated; what a call promises stays in the SPEC, where it is written once.
- A deterministic output turns "what did this squash change in the interface" into a diff.
- Who calls an item from outside its unit is what decides whether it may change; the call edges already answer it.

## Choices the designer made in the text

- A unit is a crate or package as rule 60 already reads them, since Ting knows no zones; a zone is given as its
  units.
- A stable id is written `{#<id>}` at the end of a heading or a rule's bold lead, and a section names an item by
  writing it in backticks. Neither exists in the SPEC yet; the rule applies when they do.
- Rust `pub` counts only when reachable from the crate root, since an unreachable `pub` is not part of the surface.
