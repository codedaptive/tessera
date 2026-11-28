# 0005. Every language is proved against the fork on public sample repos; we fix only Swift, Rust and Apple languages

- Date of the decision: 2026-10-31
- Decided by: Bob
- Formerly RULINGS.md R-5

## What changed in the spec

- `MISSION-tessera-2026-10-30.md`, "What it must match", items 1 and 2: the reference is our TypeScript fork, and becomes upstream's official release when the fork is abandoned; all of CodeGraph's languages work before Tessera replaces the fork; we fix only Swift, Rust and the Apple languages.
- `MISSION-tessera-2026-10-30.md`, "Done", item 3: the two proofs for each language, the sample repos, "skipped, never passed", and the correct-answer checks.

## Why

Real code catches what thin unit tests miss, and one way of comparing serves every language. The reference is our fork because it carries the fixes we are sending upstream.

## Consequences

- A bug in another language is reported to the CodeGraph project, and Tessera matches the fork there, bug included.
- Not chosen: proving only on mootx01-ce; fixing every language ourselves; comparing against upstream now.
