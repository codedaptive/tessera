# Slop receipt: spec for Tessera (2026-11-02, Designer-Model; approved by Bob, R-9: built last)

Source: SlopCodeBench (arXiv 2603.24755) and its reference tool `scb-check` (gabeorlanski/scb-check), which
computes the paper's two metrics for Rust (not Swift). Tessera already walks every callable in Swift and Rust with
tree-sitter; the metrics are a small extraction on that walk. The receipt is a deterministic measure of a change's
slop, written beside the test record, read by the request-lead (send-back bound), the change-reviewer, the janitor
and roleperf.

## The two metrics (the paper's definitions, unchanged)

1. **Erosion** = share of the codebase's complexity mass held by callables with cyclomatic complexity > 10, where
   mass(f) = CC(f) x sqrt(SLOC(f)). Also **cognitive erosion**, the same with cognitive complexity > 10.
2. **Verbosity** = |flagged lines ∪ clone lines| / LOC, in [0, 1]. Flagged lines come from ast-grep slop rules
   (the paper's 137 are Python; Swift and Rust sets are ours to write) and structural rules (trivial wrapper,
   low-use short function). Clone lines from structural duplication (token-shingle over callable bodies).

Reference numbers on moot Rust kits today (scb-check, 2026-11-02): AriaMcpKit verbosity 0.058, erosion 0.284,
cognitive 0.643; CorpusKit 0.051 / 0.339 / 0.705; PersistenceKit 0.062 / 0.127 / 0.424. Paper's human panel:
0.19 / 0.34; agent checkpoints 2.3x and 2.0x those.

## What Tessera adds

- Per callable: CC, cognitive complexity, SLOC, mass. (The walk already has the nodes.)
- Per file and per directory: total mass, high-CC mass, erosion, cognitive erosion, LOC, clone lines, flagged lines,
  verbosity, callables, high-CC callables.
- Clone detection over callable bodies (normalised tokens, shingle length configurable, default the paper's).
- Structural rules: trivial wrapper (body is one call), single-use callable (one caller, short), unused symbol
  (already `orphans`).
- `slop <path> [--base <commit>]`: the numbers for the path at HEAD, and with `--base`, the delta against that
  commit for the files that changed. JSON and text, same tool name on MCP and CLI as every other Tessera command.
- ast-grep rules are NOT inside Tessera: `make slop-check` runs `sg scan` with our Swift/Rust rule sets and merges
  the flagged lines into the receipt.

## The receipt (`make slop-check BASE=<commit> FILES=<declared set>`)

JSON, one per unit, stored with the test record:
erosion_before, erosion_after, cog_erosion_before/after, verbosity_before/after, clone_lines_added,
flagged_lines_added, high_cc_callables_added (with names), orphans_added, lint_deltas (clippy, swiftlint),
lines_added, lines_removed, files_outside_declared_set, scratch_files_left.

## The bound (request-lead; proposed defaults, Bob sets them)

Send back with Reason `slop` when any of: a new callable with CC > 10; erosion of a touched file rises; any clone
lines added; any file outside the declared set; any scratch file left; lines_added more than 1.5x the contract's
estimate. The coder that made it cleans it.

## Validation

Tessera's Rust erosion and clone numbers must match scb-check on the three kits above within rounding before the
receipt is trusted; Swift has no reference, so its CC is checked against SwiftLint's `cyclomatic_complexity` on a
sample of functions.

## Not in this spec

The janitor (debt-triggered cleanup requests) and the refiner model choice: both depend on the receipt existing.
