# 0017. Tessera reads history: sparse and layered indexes, and one version-control seam

- Date of the decision: 2026-11-11
- Decided by: Bob
- Formerly RULINGS.md R-24

## What changed in the spec

- `SPEC-codegraph-server-2026-10-30.md`, rules 3, 7 and 11, amended: an index covers the paths its folder holds; a call on a registered folder is answered over its base; registration, overlays, merged answers, no mixed revisions and landings that fold into the base.
- `SPEC-codegraph-server-2026-10-30.md`, "Version control", rule 19, added: Tessera reads version control and never writes it, through one seam.
- `MISSION-tessera-2026-10-30.md`, "Beyond the fork", Reading history: what is new beyond the fork, and that it stays outside Done.

## Why

The branch flow and Forge need these answers from the tool agents already call. Building the copy-in for every folder and then tearing it out, or building direct git calls and then putting a seam over them, would both be rewrites.

## Consequences

- A request working on a few files never indexes the whole repo.
- The comparison with the fork is unchanged; the new parts are counted on their own.
- Not chosen: deferring it all until after parity; an index copied into every request folder; finding moved symbols through git's rename detection; leaving git as the only possible version control.
