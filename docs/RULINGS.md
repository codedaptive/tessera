# Rulings

Bob's rulings, numbered, never renumbered. Each: question, answer, reason, what was not chosen.

## R-1. Kernel-only differences do not fail the parity test (Bob, 2026-10-31)
- Question: at the Done gate (MISSION:47), do answer differences caused only by the fork's kernel fixes not yet merged upstream count as parity failures?
- Answer: no. Each is listed as a known difference; Tessera replaces the fork only after those fixes are merged upstream and pulled into `kernel/`.
- Reason: aim at where both tools end up (upstream with the fixes merged), not at where the fork is stopped now; MISSION:32-36 requires upstream's kernel, unchanged.
- Not chosen: failing parity on them; taking the fork's kernel instead of upstream's.

## R-2. Tessera uses its own database format, built on Moot's libraries (Bob, 2026-10-31)
- Question: must Tessera read and write CodeGraph's index files (MISSION "What it must match" 3)?
- Answer: no. Tessera has its own database format on PersistenceKit; parity compares answers, not files.
- Reason: the index files are disposable caches (9 on this machine, 9 MB to 666 MB, 8 of them created the day before), and our own libraries make the Swift port and Forge integration easier.
- Not chosen: CodeGraph's schema through plain rusqlite with PersistenceKit only for a sidecar file.

## R-3. Moot code comes from the published Moot library repos (Bob, 2026-10-31)
- Question: which Moot code and commit do the Kit dependencies use?
- Answer: the published repos under `~/devlop/published-moot-libs` (PersistenceKit and QueueKit in `moot-system`, CorpusKit in `moot-memory`), at their current release, v1.1.0 on branch `1.1.x`, kept up to date.
- Reason: Moot is being rewritten, but its published interface has been stable across versions.
- Not chosen: fulcrum's pin of mootx01-ee (53c62ab074); a pin of the in-progress moot repo.

## R-4. Tessera's MCP server gets botLink (Bob, 2026-10-31)
- Question: does Tessera offer a one-shot command path for agents that cannot hold an MCP connection (cloud agents such as Grok Bot)?
- Answer: yes. `tessera botlink` (also invoked as `tessera-botLink`) with `ping`, `list`, `call` and `rpc`, behaving as mootx01's botLink (mootx01-ee `docs/specs/MOOTX01_BOTLINK_SPEC.md`, `apps/mootx01/rust/src/commands/botlink.rs`): one process per MCP operation, JSON on stdout only, local only, talking to the one Tessera server on the machine.
- Reason: cloud sandbox agents will do coding and design work; a cloud agent such as Grok Bot gains most from the graph tools (blast radius, callers, impact, explore) over a codebase it cannot index itself. The agents that reach Moot through botLink reach Tessera the same way.
- Not chosen: MCP clients only.
