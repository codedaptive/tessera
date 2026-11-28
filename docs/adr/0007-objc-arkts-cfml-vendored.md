# 0007. objc, arkts and cfml are built, their grammar C vendored in the repo

- Date of the decision: 2026-11-02
- Decided by: Bob
- Formerly RULINGS.md R-8

## What changed in the spec

- `MISSION-tessera-2026-10-30.md`, "What it's built from", item 3: grammars compiled from C are vendored and never fetched at build time; objc, arkts and cfml are built like every other language and come last in extract's grammar order.

## Why

All of CodeGraph's languages are required before Tessera replaces the fork. The repo is private and the size is acceptable.

## Consequences

- The repo carries three grammars of 24 to 43 MB each.
- A build needs no network for its grammars.
- Not chosen: fetching the grammar C at build time; leaving the three languages out.
