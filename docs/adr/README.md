# Architecture decision records

An ADR records why and when the spec changed: the date of the decision, who made it, which document and section changed, why, and what followed. The spec says what to build. Nothing is built from an ADR, and an ADR is never cited for what to do: cite the spec. A new decision gets one new ADR, numbered next in order, in the same change that updates the spec. ADRs 0001 to 0026 were written on 2026-11-28 and are numbered by the date of the original decision; 0001 to 0025 come from the rulings in `docs/RULINGS.md`, which is now frozen.

- [0001](0001-kernel-differences-are-not-parity-failures.md) (2026-10-31): Kernel-only differences do not fail parity.
- [0002](0002-own-database-format.md) (2026-10-31): Tessera uses its own database format, built on PersistenceKit.
- [0003](0003-moot-kits-from-published-repos.md) (2026-10-31): Moot code comes from the published Moot library repos.
- [0004](0004-botlink.md) (2026-10-31): Tessera's MCP server gets botLink.
- [0005](0005-languages-proved-against-the-fork.md) (2026-10-31): Every language is proved against the fork on public sample repos; we fix only Swift, Rust and Apple languages.
- [0006](0006-kit-problems-listed-not-patched.md) (2026-10-31): Moot Kit problems are listed and worked around, not patched.
- [0007](0007-objc-arkts-cfml-vendored.md) (2026-11-02): objc, arkts and cfml are built, their grammar C vendored in the repo.
- [0008](0008-slop-receipt-built-last.md) (2026-11-02): The slop receipt is part of Tessera and is built last.
- [0009](0009-one-objective-per-file.md) (2026-11-03): A file does one discrete thing, at about 150 lines of code.
- [0010](0010-the-forks-code-decides.md) (2026-11-04): The fork's code decides behaviour.
- [0011](0011-all-work-through-the-kits.md) (2026-11-04): All work flows through the Moot Kits; no side doors.
- [0012](0012-queue-cleanup-through-queuekit.md) (2026-11-04): The builder queue's done rows are cleaned only through QueueKit.
- [0013](0013-daily-maintenance-window.md) (2026-11-04): The server runs a daily maintenance window.
- [0014](0014-reference-pinned-to-hub-release.md) (2026-11-04): The reference is codegraph-hub 1.6.2-sm.12.
- [0015](0015-maintenance-one-job-per-step.md) (2026-11-04): Maintenance is one job per step; the Kit release check reads the published repos' tags.
- [0016](0016-workspace-crates-by-command.md) (2026-11-05): Tessera is a Cargo workspace of crates drawn by command.
- [0017](0017-reading-history.md) (2026-11-11): Tessera reads history: sparse and layered indexes, and one version-control seam.
- [0018](0018-the-command-is-ts.md) (2026-11-16): Tessera's command is `ts`.
- [0019](0019-slop-measures-are-a-linkable-crate.md) (2026-11-16): Tessera's slop measures are a crate another tool can link; the merged receipt is Temperare's.
- [0020](0020-kits-pinned-to-mootx01-ee.md) (2026-11-17): The Moot Kits are pinned to one mootx01-ee commit until Moot publishes.
- [0021](0021-install-contract.md) (2026-11-18): Each tool installs itself the same way, modelled on mootx01 install.
- [0022](0022-mit-license.md) (2026-11-18): Tessera is MIT licensed.
- [0023](0023-tokens-saved-estimate.md) (2026-11-20): Every answer that replaces reading opens with a tokens-saved estimate.
- [0024](0024-speed-judged-on-the-machine-as-it-is.md) (2026-11-21): The speed measure is judged on the machine as it is.
- [0025](0025-http-transport.md) (2026-11-23): Sessions reach the one server over MCP streamable HTTP; the stdio relay is the fallback.
- [0026](0026-kernel-fixes-carried-ahead.md) (2026-11-27): A fix sent upstream may be carried in `kernel/` until upstream merges it.
- [0027](0027-kernel-pinned-to-team-codegraph.md) (2026-11-28): The kernel is team-codegraph's published `codegraph-kernel`, pinned by commit; Tessera carries no change. Supersedes 0026.
- [0028](0028-done-in-two-halves.md) (2026-11-28): Done has two halves: the core answers at least as fast, and the rest of the charter.
- [0029](0029-match-narrowed-to-core-answers.md) (2026-11-28): What Tessera must match is narrowed to the core answers.
- [0030](0030-xiu-part-a-readings.md) (2026-11-28): What the Xiu contract leaves open for Part A is settled in the server spec.
- [0031](0031-cli-through-the-server.md) (2026-11-28): The command line goes through the server, with no in-process fallback.
- [0036](0036-the-command-is-ccting.md) (2026-11-29): The command is `ccting`, with no second name. Supersedes 0018.
- [0037](0037-windows-done-on-gammaai.md) (2026-11-29): Done item 10 is met on gammaAI through `make windows-run`.
- [0045](0045-the-promises-kept.md) (2026-12-02): Done gains a third part, the promises an outside review checked: two scorecards, absence, uncertainty, freshness and a portable build.
