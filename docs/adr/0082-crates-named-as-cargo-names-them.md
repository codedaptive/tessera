# 0082. Crates are named as Cargo names them

- Date of the decision: 2026-12-10
- Decided by: the designer, on Orc-Ting's question from Orc-Xiu (#25256, #25255) and the resolve lane's (#25301),
  while Bob was away. It makes rule 62 say what its own definition ("the name other crates write for it") means.

## What changed in the spec

- Rule 62: C1's `crate` is the `[lib]` target's `name` when the manifest sets one, else the package name with `-` as
  `_`.
- Rule 62: the resolver names crates the same way. The package-derived spelling does not resolve when the `[lib]`
  name differs. A dependent names a dependency by its renamed key (`package = ...`), else by the dependency's own
  `[lib]` name when its manifest is on disk, else by its package name with `-` as `_`. A `[lib]` name change
  re-resolves the files that depend on it.

## Why

- Rust code names a crate by its `[lib]` name. Ting gave the package name, so a crate with its own lib name was
  named wrongly to Xiu and its `use other::...` edges did not resolve.
