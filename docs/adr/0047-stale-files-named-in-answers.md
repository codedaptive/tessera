# 0047. Stale files are named as `Stale:` lines and `staleFiles`

- Date of the decision: 2026-12-03
- Decided by: the designer, from server spec rules 45 and 53, while Bob was away

## What changed in the spec

- `SPEC-codegraph-server-2026-10-30.md`, rule 53, third bullet: the list of stale files now has a form.
  - Every stale file the answer used is listed, none cut by a limit, by its path relative to the project root.
  - In text, one `Stale: <path>` line per file, after the completeness line and before the `Index:` lines.
  - In JSON, `"staleFiles": ["<path>"]` after `indexState`, left out when no file is stale.

## Why

Rule 53 said an answer lists each stale file it used, but named no text line and no JSON key, while its other two bullets and rule 45 name both (Orc #19494). The tools lane had to pick one to build items 13 and 15, and it already prints the form above in `orphans` and `impact` (tools #19492). The spec takes that form, since it fits rules 45 and 53 as written: one plain line per fact in text, one camelCase key beside `indexState` in JSON.

## Consequences

- No new work is ordered: the tools lane keeps what it built. Every other answer that rule 53 covers uses the same form.
