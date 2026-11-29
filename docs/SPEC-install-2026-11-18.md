# Install: spec for Tessera (2026-11-18, Designer-Tessera)

Each tool installs itself the same way, modelled on `mootx01 install`. The same contract holds in Tessera
(`ts`), Mortar (`mr`) and Temperare (`tm`), and each repo writes its own code in its cli lane. The model is
`mootx01 install` (mootx01-ce `apps/mootx01/Sources/mootx01/Commands/InstallCommand.swift`). Where a line below
does not settle a detail, the model does. `docs/adr/` records when this spec changed and why.

## Where things go

1. **`tessera install` places the binary at `~/.local/bin/tessera`, with no root.** The long name is the real
   file. If `~/.local/bin` is not on PATH, install says so, as the model does (InstallCommand.swift:602-606).
2. **Config goes in `~/.config/tessera`, state and caches in `~/.local/state/tessera`** (XDG: `$XDG_CONFIG_HOME`
   and `$XDG_STATE_HOME` when they are set). The server's state directory (lock, sockets, maintenance record)
   defaults there instead of the fork's `~/.codegraph`; `CODEGRAPH_STATE_DIR` still overrides it.
3. **A package manager's binary is used where it is.** When the running binary is under a package manager prefix
   (`/opt/homebrew`, `/usr/local`), install skips placement, as `mootx01 install --no-place` does. `--no-place`
   forces the skip.

## The short name

4. **`ts` is a symlink to `tessera`, never a hard link,** so an upgrade of `tessera` carries the link with it.
5. **Before linking, install looks up `ts` on PATH.** If another program already owns the name (moreutils' `ts`),
   install skips the link and says so. `--short-name` forces the link.

## Harness wiring: offered, never required

6. **The bare binary works alone.** Nothing below is needed to run `tessera`.
7. **`--target`** is a comma list of detected harnesses (`claude`, `codex`, `cursor`). The default is an
   interactive picker. **`-y`** installs everything detected, with no prompts: every detected harness, and
   `--mode both` unless `--mode` is given.
8. **`--mode skill`** writes Tessera's skill file. For Claude Code that is `~/.claude/skills/tessera/SKILL.md`;
   with `--location local`, the project's `.claude/skills/tessera/SKILL.md`. The skill text ships inside the
   binary, so it matches the installed version.
9. **`--mode mcp`** wires Tessera's MCP server, as the model wires its own; **`--mode both`** does both. The entry
   is named `codegraph`, so the tools keep the names `mcp__codegraph__codegraph_*` (MISSION, "Names") and the
   worktree hook's matcher still matches (`SPEC-codegraph-server-2026-10-30.md` item 7). **HTTP first:** a harness
   whose MCP config takes a URL gets the HTTP entry (`SPEC-codegraph-server-2026-10-30.md` items 20-21), and one
   that does not (Claude Desktop) gets `serve --mcp`. Install's output and the README describe HTTP first.
   - The port and the headers are as `SPEC-codegraph-server-2026-10-30.md` items 20 and 21 say.
   - An HTTP entry cannot start the server. So an install that writes one also registers a per-user login service
     that runs the server and restarts it (a launchd LaunchAgent on macOS, a systemd user unit on Linux), and
     starts it at once.
10. **Install never replaces what it did not place.** If a harness already has a `codegraph` MCP entry, or a
    `tessera` skill file, that install did not write (the fork's entry on Bob's Mac), install leaves it, skips that
    step and says so. The model does the same with a foreign entry (InstallCommand.swift:252-253).
11. **Install writes no hooks.** codeteam deploys the worktree hook (`SPEC-codegraph-server-2026-10-30.md` item 14).

## Uninstall

12. **`tessera uninstall` removes exactly what install placed,** and nothing else: the binary, the link, skill
    files, MCP entries and the login service. Install records each thing it placed in its state directory, and uninstall removes what
    that record names. It never touches a project's index, the state the server keeps, or anything of the fork's.

## Version

13. **`tessera --version` prints the version and the commit** it was built from.

## Against the fork

14. The fork's installer stays left out (MISSION, "Left out"); this replaces it. The state directory default
    (item 2) and the `--version` line (item 13) differ from the fork, and each is a row in parity's known
    differences.

## Tests

15. Install and uninstall into a temporary HOME; the symlink, and the clash with another `ts` on PATH; harness
    detection on fake config dirs; skipped placement under a fake package-manager prefix.
16. Bob asked for a report when this has landed and `tessera install -y` works on his Mac.

## Done

17. Install is outside Done (MISSION, "Beyond the fork"). It lands when it is ready; Done does not wait on it.
