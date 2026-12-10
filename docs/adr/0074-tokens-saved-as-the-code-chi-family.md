# 0074. Tokens saved counts as the Code Chi family does, and is mandatory

- Date of the decision: 2026-12-10
- Decided by: Bob, 2026-12-10: tokens-saved is mandatory in every Code Chi tool (relayed by Orc-Ting #24734). Written
  in by the designer from Tao's `docs/spec/SPEC-savings.md`, the family's reference.
- Amends: server spec rules 24-30; rule 31 ("a milestone after Done") is removed.

## What changed in the spec

- Rule 24: the line carries the family's ask, ending `e.g. "🌱 ccting saved ~N tokens this turn"`; tokens are
  characters / 4 rounded half up, N floored at 0, P rounded down; no line at B 0, with no session, or under `--json`.
- Rule 25: the once-per-session credit is kept in a keys file per `CODETEAM_SESSION`, as Tao's.
- Rule 26: the `saved` object carries the family's fields.
- Rule 27: the switch is `~/.config/ccting/config.toml`, `savings_line = false`; a bad file is ignored with one stderr
  line.
- Rule 28: the log line's fields, the no-session rule, append-only writes, no write through a symlink, the 16 MiB bound.
- Rule 29: help and skill text say what the number is.
- Rule 31 is gone: the count ships now, not after Done.

## Why

- Every Code Chi tool reports savings the same way, so one deck totals them. Ting's baseline (rule 25: the files
  holding the answer's symbols, at most 8) stays its own, since Ting replaces reading files, not engine output.
