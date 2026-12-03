# 0053. A layer holds the paths its scope changes; an index with no digest walks once

- Date of the decision: 2026-12-03
- Decided by: the designer, on the sync lane's re-preflight (sync #19847) backed by Orc-Tessera (#19848), while Bob was away

## What changed in the spec

- `SPEC-codegraph-server-2026-10-30.md`, rule 11:
  - The overlay definition gains a third kind of path: those whose scope differs from the base's.
  - **Scope files** gains two bullets.
    - An index or layer with no digest recorded reads as changed, walks the tree once and records one.
    - A layer whose digest changed is rebuilt by walking its folder against the base under the new scope. It holds the paths the new scope brings in, and a hidden marker for each base path the new scope puts out.

## Why

- ADR 0052 said a layer whose digest changed walks the tree again. A layer holds only the paths that differ from its base, and those came from version control alone, so a walk for a layer, and a way to hide a base path the new scope excludes, were not defined. Rule 11 already settles the outcome: a merged answer equals the answer from one index synced with the same changes. A path in scope for the folder and not for the base is such a difference, and so is the reverse. The layer holds it as it holds any changed path, and a path put out of scope is hidden as a deleted path is.
- Every index made before ADR 0052 has no digest. It has to read as changed, or a scope edit made before the upgrade would never be seen. Rule 56 does the same for the incomplete mark on an index made before that rule. The cost is one walk per index after the upgrade.

## Consequences

- The sync lane ships the digest for indexes first and for layers after, by the rebuild above.
