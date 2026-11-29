# 0016. Tessera is a Cargo workspace of crates drawn by command

- Date of the decision: 2026-11-05
- Decided by: Bob
- Formerly RULINGS.md R-22

## What changed in the spec

- `MISSION-tessera-2026-10-30.md`, "How the code is written": a Cargo workspace shipped as one binary; a command's code is its crate; shared code is a crate below; one crate names every command and tool.
- `CHARTER-small-code-files-2026-10-30.md`, "Naming (Rust)": each crate's `lib.rs` is its bridge.

## Why

Tessera was first built as one crate, so any edit rebuilt the whole library test binary, and more than half of a day's job-hours went to compiling. With crates drawn by command, an edit rebuilds its crate and the crates above it, never the rest.

## Consequences

- The read side depends on neither extract nor resolve, and each crate's tests build alone.
- The product still ships as one binary.
- Which lane owns which crate is team setup, not spec.
- Not chosen: one crate per lane; keeping one crate; a partial split; splitting `resolve` and the tree-sitter core by language now.
