# Changelog

All notable changes to Tessera are recorded here, newest first. Tessera has not published a release; the first
entry describes what the source holds at version `0.1.0`.

## Unreleased: 0.1.0 (pre-release)

No release has been published. Tessera is still being compared with CodeGraph, answer for answer; until that is
finished, treat it as a preview.

### What is in the source

- **One binary, two names.** `make bin-release` builds `tessera` and a `ts` symlink to it.
- **Index commands:** `init`, `index`, `sync`, `status`, `checkpoint` (with `--fresh`), `unlock`, `uninit`.
- **Question commands:** `explore`, `context`, `query`, `node`, `callers`, `callees`, `impact`, `implementations`,
  `affected`, `files`, `cycles`.
- **Change commands:** `grep`, `blast`, `orphans`, `suspects`.
- **Server commands:** `serve --mcp` (with `--focus` and `-p, --path`), `daemon` (with `--stop`), `project`
  (`list`, `pin`, `unpin`, `remove`), `botlink` (`ping`, `list`, `call`, `rpc`).
- **Hook commands:** `worktree-hook` and `prompt-hook`, for Claude Code.
- **Setup commands:** `install` places the built binary in `~/.local/bin` without root, links `ts` and
  `tessera-botLink`, and wires Claude, Codex or Cursor (skill file, MCP entry or both); `uninstall` removes exactly
  what install recorded. `--version` prints the version and the build's commit.
- **MCP tools,** under CodeGraph's names: `codegraph_explore`, `codegraph_search`, `codegraph_callers`,
  `codegraph_callees`, `codegraph_impact`, `codegraph_node`, `codegraph_status`, `codegraph_files`,
  `codegraph_grep`, `codegraph_blast`, `codegraph_orphans`, `codegraph_suspects`. `codegraph_explore` is the one
  listed by default; `CODEGRAPH_MCP_TOOLS` lists others.
- **The index:** `.codegraph/tessera.db` in each project, in Tessera's own format, built on Moot's PersistenceKit
  over SQLite. It does not read or write CodeGraph's index.
- **Worktree indexes:** a git worktree with no index gets one copied from an indexed worktree of the same
  repository on its first call.
- **One server per machine,** on a local Unix socket, with a separate builder process that builds and syncs
  indexes for the server and watches the files of open projects.
- **The parsing kernel:** CodeGraph's `codegraph-kernel/`, used unchanged under its MIT license, with vendored
  grammars for the languages it lacks.

### Not built yet

- `--help` on `grep`, `blast`, `orphans`, `suspects`, `daemon` and `botlink`.
- A packaged or signed release.

### Known gaps

- A fresh clone does not build: the root `Cargo.toml` names the grammar crate and Moot's kits by a path on the
  build machine.
- CodeGraph's web UI, `telemetry` and `upgrade` are left out by design.
