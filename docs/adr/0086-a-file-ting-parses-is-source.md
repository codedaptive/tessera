# 0086. A file Ting parses is a source file

- Date of the decision: 2026-12-10
- Decided by: the designer, on Coord-tools' question (#24989), applying Bob's principle in 0077 ("counts only files
  that can hold code edges").
- Amends: 0077.

## What changed in the spec

- Rule 46: a file Ting parses is a source file whatever its kind (`.yaml`, `.xml`, `.properties`), so one that fails
  to parse counts as `not-indexed`. The example of data files names only files Ting does not parse (`.toml`,
  `.json`, `.lock`, `.md`).
- `completeness.dataFiles` is in the JSON only; no text line names it.

## Why

- 0077 listed `.yaml` as data, but Ting reads edges from YAML (Spring config), so a YAML file can hold code edges.
