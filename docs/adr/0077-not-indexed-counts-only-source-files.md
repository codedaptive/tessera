# 0077. `not-indexed` counts only source files

- Date of the decision: 2026-12-10
- Decided by: Bob, 2026-12-10, answering question `rule46-config-files` (creator #24983): "(a)". The option: "'Not
  indexed' counts only files that can hold code edges: source files Ting failed to parse, and source files in a
  language Ting does not parse. Data and config files (.toml, .json, .lock, .yaml, .md and the like) are left out of
  it, and shown instead as a separate informational count that never makes an answer incomplete."

## What changed in the spec

- Rule 46, `not-indexed`: only source files count, under every clause. A source file's extension is a Linguist
  `programming` language, or Ting parses it.
- Data, config, markup and prose files are given as `completeness.dataFiles` in JSON, left out when 0, and never
  named in the text line.

## Why

- On a 30-file Rust repo every answer read "May be missing edges: 24 files not in the index": the TOML, lock and
  Markdown files. None can hold a caller, so the answer was complete and said otherwise.
- Xiu refuses a rename or delete on an incomplete answer, so it refused on every Rust repo.
