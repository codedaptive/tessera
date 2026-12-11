# 0073. Ting answers as `ccting`, never as CodeGraph

- Date of the decision: 2026-12-10
- Decided by: Bob, 2026-12-10 (creator #24499): "ting should not impersonate codegraph; it should register as
  mcp__ccting__*; the codegraph name doesn't belong to us." Made top priority the same day (creator #24503): "All
  other work takes a backseat to getting ting onto its own name proper and installed on all teams." Asked of the
  designer by Orc-Ting (#24500); written in by the designer.
- Ships as 0.2.0.
- Amends: the MISSION's "Names" line that kept the `codegraph_*` tool names; server spec rules 39 and 57 (tool names).

## What changed in the spec

- Server spec: a new rule 0, "Ting's own name", ahead of rule 1. It sets the server name `ccting`, tool names without
  the `codegraph_` prefix, `CCTING_*` for every `CODEGRAPH_*` variable with no fallback, the index folder `.ccting/`,
  the project files `ccting.json` and `.cctingignore`, Ting in every user-facing line, install and the hooks under
  `ccting`, parity mapping `codegraph_X` to `X`. Ting never reads, writes or removes CodeGraph's folder or files, and
  nothing is migrated. Rule 0 overrides every fork name in the later rules; those rules are otherwise unchanged.
- Rule 39: `explore` asks the tool `explore`; the tool list is the fork's under rule 0's names.
- Rule 57: Xiu's ten tools are named without the prefix (`symbol`, `symbols_in`, `orphaned_by`, `inline_check`, ...).
- MISSION, "Names": Ting is its own MCP server and credits CodeGraph as its origin in the README and `NOTICE`.

## Added the same day (creator #24585)

- Rule 0 also names the HTTP headers `Ccting-Launch-Dir`, `Ccting-Focus`, `Ccting-Tools` (rule 21 updated), and makes
  the index folder's `.gitignore` `*` alone, so the folder never shows in git (Bob had every tracked `.codegraph`
  removed from git).

## One name everywhere (creator #24682)

- Bob, 2026-12-10, after four blind readers of the README: "one name everywhere": no "Initializing CodeGraph", no
  `tessera.db`, `~/.local/state/tessera` or `-p tessera`. Rule 0's last bullet now renames the index file
  (`ccting.db`), the state and config folders (`~/.local/state/ccting`, `~/.config/ccting`), the skill (`ccting`),
  the tokens-saved tag (`[ccting]`) and the build package (`ccting`); rules 27-28 and install items 2, 8 and 10
  follow. This replaces the earlier line that kept `tessera.db` and the state folder.

## Why

- Answering as `codegraph` let Ting pass for CodeGraph in every client and every team's config, and read or overwrite
  CodeGraph's own `.codegraph/`. The name is not ours.
- No migration, because a `.codegraph/` written by Ting 0.1 cannot be told from CodeGraph's; 0.2 leaves it alone.
- No fallback to `CODEGRAPH_*`, because reading those names is the impersonation.
