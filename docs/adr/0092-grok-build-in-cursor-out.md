# 0092. Install offers Grok Build, not Cursor

- Date of the decision: 2026-12-11
- Decided by: Bob, via creator #25840. Spec text by the designer while Bob was away.
- Amends: 0021.

## What changed in the spec

- `SPEC-install` item 7: the harnesses are `claude`, `codex` and `grok`. `grok` is Grok Build, CLI and desktop app,
  detected by `~/.grok` or `grok` on PATH. Cursor is not offered, and install never writes `~/.cursor`. The picker asks
  for each harness and changes nothing without a yes.
- Item 8: Grok Build's skill is `~/.grok/skills/ccting/SKILL.md`.
- Item 9: Grok Build gets `serve --mcp`, added with `grok mcp add ccting -- <binary> serve --mcp` and removed with
  `grok mcp remove ccting`. The line that kept Cursor on `serve --mcp` is gone.

## Why

- Bob's order. The Grok Build desktop app ships as a rebuilt Cursor (its bundle still reads Cursor) and runs its agent
  from `~/.grok`, so `~/.cursor` is no longer where the agent reads its settings.
- `serve --mcp`, not HTTP: `grok mcp add --header` takes fixed values only, so the entry cannot fill
  `Ccting-Launch-Dir` from `${PWD}`, and item 9 already gives such a harness `serve --mcp`.
- `grok mcp add` over hand edits, as creator asked: Grok keeps its own config file's shape.

## Open

- On Bob's Mac the desktop app lists the skills in `~/.grok/skills`, but the only MCP server it called that day came
  from a plugin, not from `[mcp_servers]` in `~/.grok/config.toml`. The README names the desktop app as wired only once
  the install test shows it lists `ccting`'s tools.
