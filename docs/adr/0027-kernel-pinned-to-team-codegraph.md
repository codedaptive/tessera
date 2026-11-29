# 0027. The kernel is team-codegraph's published `codegraph-kernel`, pinned by commit; Tessera carries no change

- Date of the decision: 2026-11-28
- Decided by: Bob
- Supersedes 0026

## What changed in the spec

- `MISSION-tessera-2026-10-30.md`, "What it's built from", item 1: the parser is `codegraph-kernel` as published by team-codegraph, pinned by commit and copied unchanged. A fix goes to team-codegraph, and Tessera moves its pin; Tessera carries no change of its own. `docs/KERNEL.md` records the pin.
- `MISSION-tessera-2026-10-30.md`, "What it must match", items 1 and 2: "upstream's kernel" is now the pinned kernel, and a language bug is reported to team-codegraph.

## Why

0026 let Tessera carry a fix in `kernel/` ahead of upstream. Team-codegraph has since landed the col16 fix on its own fork (`e338c28355`), so Tessera need not carry a patch: it can pin that commit. A pin keeps "copied unchanged" true, and one team owns every kernel change.

## Consequences

- `kernel/` moves from upstream `f72c9d2e` plus `733658a9` to team-codegraph's `e338c28355`. Until it does, `docs/KERNEL.md` says what `kernel/` holds.
- The fork's kernel has Swift and Rust changes of its own, so answers in those languages can move with the pin. Parity reruns those languages after the move.
- The fork's kernel may lack the upstream fixes `kernel/` took up to `f72c9d2e` (`src/ccpp/mod.rs`, `src/java.rs`). Those are team-codegraph's to carry.
- The Rust owner-scope and Swift enum-case fixes arrive as new pins, not as patches.
