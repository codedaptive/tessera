# 0102. The install spec names no release for current behaviour

- Date of the decision: 2026-12-11
- Decided by: the designer, after Bob's version rule (global rule 17, creator #25999): the release cut as 0.2.1
  ships as 1.0.0.

## What changed in the spec

- `SPEC-install` item 9: "Windows has no service in 0.2.0" now reads "Windows has no service yet".

## Why

- The line describes what install does now, not what one release did, and the next release is 1.0.0. Lines that
  record what shipped (an index left by 0.1 is not read) stay as they are.
