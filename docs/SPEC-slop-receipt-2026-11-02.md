# Slop receipt: spec for Tessera (2026-11-02, Designer-Model)

The slop receipt is part of Tessera. It is built last, after every other piece of work in the mission, so that it
measures a settled tool. It is not one of the Done conditions (MISSION, "Done"). `docs/adr/` records when this spec
changed and why.

Source: SlopCodeBench (arXiv 2603.24755) and its reference tool `scb-check` (gabeorlanski/scb-check), which
computes the paper's two metrics for Rust (not Swift). Tessera already walks every callable in Swift and Rust with
tree-sitter; the metrics are a small extraction on that walk. Tessera's report is a deterministic measure of a
change's slop.

The merged receipt is Temperare's (`tm`, the checking tool), and it is a superset of Tessera's report. It is
written beside the test record and read by the request-lead (send-back bound), the change-reviewer, the janitor and
roleperf. Temperare calls Tessera for Tessera's part when Tessera is installed, or links Tessera's measures crate and
runs it directly when it is not, and adds its own checks on top. Both tools run on their own.

## The two metrics (the paper's definitions, unchanged)

1. **Erosion** = share of the codebase's complexity mass held by callables with cyclomatic complexity > 10, where
   mass(f) = CC(f) x sqrt(SLOC(f)). Also **cognitive erosion**, the same with cognitive complexity > 10.
2. **Verbosity** = |flagged lines ∪ clone lines| / LOC, in [0, 1]. Flagged lines come from ast-grep slop rules
   (the paper's 137 are Python; Swift and Rust sets are ours to write) and structural rules (trivial wrapper,
   low-use short function). Clone lines from structural duplication (token-shingle over callable bodies). In
   Tessera's report the flagged lines are the structural rules' only; the ast-grep lines are Temperare's addition.

Reference numbers on moot Rust kits today (scb-check, 2026-11-02): AriaMcpKit verbosity 0.058, erosion 0.284,
cognitive 0.643; CorpusKit 0.051 / 0.339 / 0.705; PersistenceKit 0.062 / 0.127 / 0.424. Paper's human panel:
0.19 / 0.34; agent checkpoints 2.3x and 2.0x those.

## What Tessera adds

- **The measures crate.** CC, cognitive complexity, SLOC, mass, erosion, verbosity, clone lines and the trivial-wrapper
  rule are one crate of their own. It reads source files and needs no index, server or Tessera state, so another
  tool can link it. It is kept small, because that is what makes it worth linking. Its verbosity counts the
  lines it can see: trivial wrappers and clones.
- Per callable: CC, cognitive complexity, SLOC, mass, from the file's own tree-sitter walk (no index).
- Per file and per directory: total mass, high-CC mass, erosion, cognitive erosion, LOC, clone lines, flagged lines,
  verbosity, callables, high-CC callables.
- Clone detection over callable bodies (normalised tokens, shingle length configurable, default the paper's).
- Structural rules: trivial wrapper (body is one call), in the crate. Single-use callable (one caller, short) and
  unused symbol (already `orphans`) need the graph, so `ccting slop` adds them.
- `ccting slop <path> [--base <commit>]` runs the measures crate and adds what needs the graph: single-use callables and
  orphans. It gives the numbers for the path at HEAD and, with `--base`, the delta against that commit for the files
  that changed. JSON and text, with the same tool name on MCP and CLI as every other Tessera command.
- ast-grep, clippy and SwiftLint are NOT inside Tessera, and `make slop-check` does not merge their output: the
  merged receipt is Temperare's.

## Tessera's part of the receipt (`make slop-check BASE=<commit> FILES=<declared set>`)

JSON, one per unit: erosion_before, erosion_after, cog_erosion_before/after, verbosity_before/after (structural
flags and clones), clone_lines_added, high_cc_callables_added (with names), orphans_added, lines_added,
lines_removed.

Temperare's receipt carries these fields, and it is the one stored with the test record. It adds the rest:
flagged_lines_added (ast-grep), lint_deltas (clippy, swiftlint), files_outside_declared_set and scratch_files_left.

## The bound (request-lead, on Temperare's receipt; these values are the defaults)

Send back with Reason `slop` when any of: a new callable with CC > 10; erosion of a touched file rises; any clone
lines added; any file outside the declared set; any scratch file left; lines_added more than 1.5x the contract's
estimate. The coder that made it cleans it.

## Validation

Tessera's Rust erosion and clone numbers must match scb-check on the three kits above within rounding before the
receipt is trusted; Swift has no reference, so its CC is checked against SwiftLint's `cyclomatic_complexity` on a
sample of functions.

## Not in this spec

The janitor (debt-triggered cleanup requests) and the refiner model choice: both depend on the receipt existing.
