# Tools lane (`src/tools`, `tests/tools`)

## Purpose

The tools lane holds each MCP tool's logic and its output text. The agent reads these answers when it calls a
`codegraph_*` tool. Tessera is one Rust crate, a rewrite of CodeGraph; the target is the same tools and output
text as the pinned TypeScript fork at commit f2b04c92 (`docs/MISSION-tessera-2026-10-30.md:23-25`,
`docs/RULINGS.md` R-5 and R-1, `team/settled.md` S-6).

The lane ports these fork areas (`workcrews/tools/ledger/reports/tools-breakdown.md`, `src/tools/mod.rs`):

- `src/graph/` into `src/tools/graph/`: traversal, queries, symbol lookup, the graph reader.
- `src/search/` into `src/tools/search/`: query parsing, tokenizing, BM25 ranking, node scoring.
- `src/context/` into `src/tools/explore/context/`: context assembly and formatting for explore.
- The tool handlers in `src/mcp/tools.ts` into `src/tools/handlers/`, one folder per tool.

Status in one line: status, files, search, node, callers, callees and impact are on main; explore is on the
exchange; grep, blast, orphans and suspects are not ported. "Tools served" has the table.

## Boundary

**Owns:** `src/tools/` and `tests/tools/` (`rules/product.md`, "Each lane owns module folders under `src/`").

**Consumes, by import (counted with grep over `src/tools`, not every use reviewed):**

- `crate::store`: a read-only `Store` (`Store::open_reader`, `src/tools/graph/store_reader/store_graph_open.rs`),
  its reads and `store::location::database_path`. Store code is the store lane's.
- `crate::server`: `Tool`, `ToolCall`, `SessionCall`, `ToolRegistry` (`src/server/protocol/`); `OpenProjects`
  and `ProjectHandle` (`src/server/projects/`); `project_as_any`; `index_root_admission`; `ToolAllowlist`.
- `crate::sync`: `detect_worktree_index_mismatch`, `worktree_mismatch_notice`, `WorktreeIndexMismatch`,
  `SystemGit` (`src/tools/registry/project_tool_call_with_answer.rs`), and `SearchSink`. Sync owns the builder
  and every index write.
- `crate::shared`: `Node`, `Edge`, `NodeKind`, `EdgeKind`, `Language`, `FileRecord`, `is_test_path`,
  `is_generated_file`, `iso_utc`, `PROGRAM_NAME` and the git helpers.
- `crate::extract` and `crate::resolve`: a few helpers (`stat_of`, `hash_content`, `utf`, `strip_comments`).

**Must not:**

- Own transport, daemon, proxy or session code. Those are the server lane's (`docs/lanes/server.md`).
- Open a writer store or write index data. The server's project handles are read-side only (`docs/lanes/server.md`,
  "Storage seam").
- Change the `Tool` trait or `ToolCall` without asking the orchestrator (`design/Orc-Tessera/ledger/reports/requests/tools-handlers.md`).
- Copy a helper a second lane needs. The helper moves to the lowest shared level (`team/settled.md` S-8, S-10;
  `docs/CHARTER-small-code-files-2026-10-30.md` rule 6).
- Read `_cgExploreSession`, `__cgSessionFocus`, `__cgSessionTools` or `has_builder` from wire arguments. Trusted
  session context comes only from `SessionCall` ("Trusted session context").

## Public surface

One line per item. Paths are under `src/tools/` unless shown.

**Registry** (`registry/`)

- `tool_registry()`: `registry/tool_registry.rs`. The tools the CLI's `serve` hands the server.
- `ProjectTool`: `registry/project_tool.rs`. A handler served as the server's `Tool`; shares the admission path in
  `registry/project_tool_call_with_answer.rs`.
- `ProjectAnswer`: `registry/project_answer.rs`. The answer function a project tool is served by.
- `nearest_index_root()`: `registry/nearest_index_root.rs`. The plain index-root walk ("Known differences and open points", item 4).
- `refuse_path_argument()`, `not_indexed_text()`: `registry/`. Refusal and not-indexed answers.

**Project** (`project/`)

- `IndexedProject`: `project/indexed_project.rs`. The open project: root, read-only store, graph, search sidecar.
  It implements `ProjectHandle` (`project/indexed_project_root.rs`).
- `open_indexed_project()`: `project/open_indexed_project.rs`. The opener the server's table is given.
- `with_indexed_project()`: `project/with_indexed_project.rs`. Reaches the concrete `IndexedProject` from a handle.
- `IndexStat`, `stat_index()`: `project/index_stat.rs`, `project/stat_index.rs`. Stat of the index files.

**Graph** (`graph/`)

- `GraphReader` (trait): `graph/reader/`. The read surface every graph algorithm uses.
- `InMemoryGraph`: `graph/reader/`. A `GraphReader` over shared nodes and edges, for tests.
- `StoreGraph`: `graph/store_reader/`. A `GraphReader` over the index database.
- `SymbolLookupHost` (trait), `lookup_symbol_nodes()`, `qualified_symbol_matches()`: `graph/symbol_lookup/`.
- Traversal (callers, callees, impact, paths): `graph/traversal/`.

**Handlers** (`handlers/`)

- `handle_search()`, `search_definition()`: `handlers/search/`.
- `handle_node()`, `node_definition()`, `NodeArgs`: `handlers/node/`.
- `handle_callers()`, `callers_definition()`: `handlers/callers/`.
- `handle_callees()`, `callees_definition()`: `handlers/callees/`.
- `handle_impact()`, `impact_definition()`: `handlers/impact/`.
- `handle_files()`, `files_definition()`: `handlers/files/`.
- `handle_status()`, `status_definition()`: `handlers/status/`.
- `find_all_symbols()`, `SymbolMatches`: `handlers/symbols/`. The definitions a name names, with the did-you-mean
  and the aggregation notes.
- `handle_explore()`, `build_explore()`, `explore_definition()`: `handlers/explore/`. Explore's plain entry
  (exchange only).
- `handle_explore_with_capabilities()` (crate-visible): `handlers/explore/`. Explore with the trusted
  `node_listed` flag (exchange only).

**Explore** (`explore/`, exchange only)

- `ExploreSessionState`, `EXPLORE_SESSION_LIMITS`: `explore/session/`. Bounded per-session history. Not wired into
  production ("Trusted session context").
- `ExploreLineRange`, `ExploreEmission`, `ExploreCallRecord`, `ExploreSessionView`, `ExploreProjectState`:
  `explore/session/`.
- `symbols_in_spans()`: `explore/dedup/`. `symbols_not_in_ranges()`, `symbols_between_ranges()`: `explore/source/`.

**Search, disk and text**

- `SearchReader`, `SearchWriter`: `search/corpus/`. The search sidecar's reader (server side) and writer (builder side).
- `tokenize`, `rank`, `scoring`, `query`, `paths`, `segments`: `search/`. Pure functions (`search/mod.rs` header).
- `path_within_root()`: `disk/path_within_root.rs`. The containment check for reading project files.
- `locale_compare()`, `truncate_output()`, `megabytes_fixed_two()`, `number_source_lines()`, `follow_up_name()`:
  `text/`. Ordering and formatting shared by several answers (the last two exchange only).

## Tools served

Source: `src/tools/registry/tool_registry.rs` on main (5e8bdd3) and on the exchange (5efe57e). Main registers
seven tools; the exchange registers eight. Tool names keep the `codegraph_*` form (`team/settled.md` S-6).

| MCP name | Handler file | State |
|---|---|---|
| `codegraph_explore` | `handlers/explore/handle_explore.rs`, `handle_explore_with_capabilities.rs`; `registry/explore_tool.rs`, `explore_tool_call.rs` | On exchange only (tools-explore, exchange 4110e4508f). Not on main. Held on K-10 ("Queue"). |
| `codegraph_node` | `handlers/node/handle_node.rs` | On main. |
| `codegraph_search` | `handlers/search/handle_search.rs` | On main. |
| `codegraph_callers` | `handlers/callers/handle_callers.rs` | On main. |
| `codegraph_callees` | `handlers/callees/handle_callees.rs` | On main. |
| `codegraph_impact` | `handlers/impact/handle_impact.rs` | On main. |
| `codegraph_files` | `handlers/files/handle_files.rs` | On main. |
| `codegraph_status` | `handlers/status/handle_status.rs` | On main. |
| `codegraph_grep` | none | Not yet ported. |
| `codegraph_blast` | none | Not yet ported. |
| `codegraph_orphans` | none | Not yet ported. |
| `codegraph_suspects` | none | Not yet ported. |

The `--fresh` and `--checkpoint` flags are in no handler on main or the exchange. They appear only in test
files (`search/corpus/writer/search_writer_rebuild_tests.rs`, `handlers/explore/explore_definition_tests.rs`).
`registry/project_tool.rs` says they are not done yet. The fresh feature is `tools-fresh` ("Queue").

Each registered project tool passes the same admission path (`registry/project_tool_call_with_answer.rs`):
index root, path-argument refusal, open, worktree-mismatch detection, the trusted focus argument, the answer, and
the worktree notice. `codegraph_status` sets its worktree notice off because it prints its own warning.

## Trusted session context

The server gives a tool two trusted inputs, separate from wire arguments (`docs/lanes/server.md`, "Trusted
tool-session context").

- **Listing policy (S-25).** `SessionCall.allowlist` (`src/server/protocol/session_call.rs`) is the session's own
  `ToolAllowlist`. On the exchange, `registry/explore_tool_call.rs` calls
  `session.allowlist.is_listed("codegraph_node")` and passes the result to
  `handle_explore_with_capabilities`. That result decides whether explore's follow-up text names
  `codegraph_node`. The plain `call` path passes `false` (`handlers/explore/handle_explore.rs`).
- **Explore session state (S-13).** `SessionCall.session_state` is one empty slot per session. The tools-side type
  `ExploreSessionState` (`explore/session/explore_session_state.rs`) is ready. Production does not use the slot yet:
  `ExploreTool::call_in_session` reads only the allowlist, and `build_explore_with_capabilities` receives
  `prior: None`. Nothing records a completed emission. The follow-up is feature `tools-explore-session`
  (`design/Orc-Tessera/ledger/reports/requests/tools-explore-split.md`, part 2). Until then, explore does not keep
  the fork's per-session history.
- **Builder presence.** `SessionCall.has_builder` reports the engine's configuration, not readiness. It is set
  only from the engine. `tools-index-root` will read it through `call_in_session`
  (`requests/tools-index-root.md`). The plain `ToolCall` carries no such flag.

The server strips `__cgSessionFocus`, `__cgSessionTools` and `_cgExploreSession` from wire arguments, and a wire
argument named `has_builder` has no influence on `SessionCall.has_builder` (`docs/lanes/server.md`).

## Module map

Folders under `src/tools/`. Each folder's `mod.rs` is the export map. The `explore/` folders and `handlers/explore/`
come with tools-explore (exchange only).

| Folder | Holds |
|---|---|
| `disk/` | `path_within_root`, the containment check for every project file read. |
| `explore/context/` | Context assembly after retrieval: expansion, code blocks, call paths, formatting (fork `src/context/`). |
| `explore/dedup/` | Symbols that overlap withheld spans. |
| `explore/diagnostics/` | Explore's diagnostics (fork `explore-diagnostics`). |
| `explore/dynamic/` | Dynamic-boundary scanning for explore. |
| `explore/session/` | `ExploreSessionState` and its bounds, view and recording (not yet wired; "Trusted session context"). |
| `explore/source/` | Source accounting: symbols between and outside delivered ranges, header symbols. |
| `graph/reader/` | `GraphReader` and `InMemoryGraph`. |
| `graph/store_reader/` | `StoreGraph`, the reader over the index database, and its symbol host. |
| `graph/symbol_lookup/` | Exact and qualified name lookup, arity and scope text rules. |
| `graph/traversal/` | Callers, callees, impact radius, paths, subgraphs. |
| `graph/queries/` | Graph-level queries (fork `queries.ts`). |
| `graph/go_package/`, `graph/cobol_copybooks/` | Go package qualifiers; COBOL copybook includes. |
| `graph/synthesized_hop/`, `graph/type_hierarchy/` | Synthesized hop text (`describe_synthesized_hop`); type hierarchy. |
| `graph/test_support/` | Test-only fixtures (`cfg(test)`). |
| `handlers/` | Shared handler helpers: read-only annotations, `projectPath` property, error answers, argument readers, number clamps. |
| `handlers/callees/`, `callers/`, `impact/` | Those tools' definitions, handlers and text. |
| `handlers/explore/` | Explore's definition, entry points, builder, and the `flow/`, `gather/`, `rank/`, `rendering/` steps (exchange only). |
| `handlers/files/` | `codegraph_files`: argument reading, glob matching, flat, grouped and tree formats. |
| `handlers/focus/` | Session focus: prefixes, in-focus tests, nothing-in-focus text. |
| `handlers/node/` | `codegraph_node`: file and symbol modes, trail, container outline, stale-file notice. |
| `handlers/search/` | `codegraph_search`: hits and their formatting. |
| `handlers/status/` | `codegraph_status`: facts, change counts (struct only), rendering. |
| `handlers/symbols/` | `find_all_symbols` and the did-you-mean and aggregation notes; shared neighbour and node-list text. |
| `project/` | `IndexedProject`, its opener, the handle downcast, and index stat. |
| `registry/` | `tool_registry`, `ProjectTool`, `ExploreTool`, index-root and refusal text. |
| `search/corpus/` | The search sidecar: `SearchReader` and `SearchWriter`. |
| `search/paths/`, `query/`, `scoring/`, `segments/` | Path, query, node-scoring and identifier-segment functions. |
| `search/rank/`, `search/tokenize/` | BM25 ranking over corpus statistics; FTS5-compatible tokenizer. |
| `text/` | Ordering and formatting helpers several answers share. |

## Fork to Rust mapping

Fork paths are from `team/settled.md` and the lane's breakdown (`workcrews/tools/ledger/reports/tools-breakdown.md`).

| Fork file or area | Rust folder | State |
|---|---|---|
| `src/graph/traversal.ts` and `queries.ts` | `graph/traversal/`, `graph/queries/` | On main. |
| `src/graph/` symbol lookup | `graph/symbol_lookup/` | On main. |
| `src/graph/dead-code.ts` | none | Not ported. Port when a handler first needs it (`tools-handlers.md` item 6). |
| `src/graph/branch-guards.ts` | `handlers/explore/flow/` (branch guard files) | Exchange only, for explore. |
| `named-symbol-flow.ts` (findAllSymbols) | `handlers/symbols/find_all_symbols.rs` | On main. |
| `src/search/` | `search/` | On main. |
| `src/context/` | `explore/context/` | Exchange only. |
| `src/mcp/tools.ts` status and files | `handlers/status/`, `handlers/files/` | On main. |
| `src/mcp/tools.ts` node, search, callers, callees, impact | `handlers/node/` and the others | On main. |
| `src/mcp/tools.ts` explore | `handlers/explore/` | Exchange only. |
| `src/mcp/explore-session-state.ts` | `explore/session/` | Ported; not wired ("Trusted session context"). |
| `explore-dedup`, `explore-diagnostics`, `dynamic-boundaries` | `explore/dedup/`, `explore/diagnostics/`, `explore/dynamic/` | Exchange only. |
| `queries-shared`, `grep`, `blast`, `orphans`, `suspects` | none | Not ported. |
| `fresh` (answer and index freshness) | none | Not ported. |
| `project-config.ts` (deprioritize) | `extract/project_config/` (extract's loader) | Loader on main; tools does not call it yet (`tools-deprioritize`). |
| `db/queries.ts` (dominant file, name substring) | store lane | Store's, not tools' (`team/settled.md` S-15). |

## Known differences and open points

Each item says where the difference is recorded.

1. **Explore history.** Explore does not keep the fork's per-session state in production. Repeated explore calls
   in one session are not deduplicated against earlier answers. Recorded: `team/settled.md` S-13;
   `tools-explore-session-seam.md`; Kong's review K-10 note on `prior: None`.
2. **Status text.** The Backend line says PersistenceKit (SQLite) with the search sidecar. The journal mode always
   reads `wal`. There is no update notice. The command hints name `tessera`. The database-open error is ours. These
   are kept on purpose: the orchestrator ruled on 2026-10-31 (tools channel, ANSWER to the tools-project report,
   item 3) and listed them as parity known differences. "Changes since index" always reads as unknown: that is a
   gap, closed by `tools-status-changes`; Auto-sync and Pending sync come with `tools-fresh`.
3. **Latest index time.** Status reads the maximum `indexed_at` over every file record. A TODO in
   `handlers/status/read_status_facts.rs` waits on `Store::last_indexed_at`, which is on the exchange and main
   (`src/store/database/reads/last_indexed_at.rs`). Switching is feature `tools-index-root`, item 2.
4. **Index root.** Tools use the plain walk (`registry/nearest_index_root.rs`). The fork's `selectIndexRoot` rules
   are in the server's `select_index_root_for_call` (`src/server/anchor/`). Feature `tools-index-root`, item 1.
5. **Shared test-path helper.** `search/scoring/is_test_file.rs` is still a tools copy beside
   `src/shared/is_test_file.rs`. Feature `tools-index-root`, item 3.
6. **Golden form.** Tools follow the MCP text form of the goldens (`**Files (46)**` items). The CLI forms are a
   later CLI feature. Ruled 2026-10-31 (the same ANSWER, item 4).
7. **Deprioritize patterns.** Tools use an empty deprioritize list. The fork reads `codegraph.json`. The loader is
   extract's (`team/settled.md` S-10). Feature `tools-deprioritize` wires it.
8. **Line limit for explore files.** Eleven explore handler files meet the 150-line limit only by packing code onto long
   lines (Kong K-10). S-32 counts lines as rustfmt lays them out, pending Bob's ruling (`team/questions.md` Q-1).
   Feature `tools-explore-split` splits them.
9. **Not ported.** `grep`, `blast`, `orphans`, `suspects`, the fresh and checkpoint flags, and dead-code. See "Tools served".
10. **Did-you-mean and aggregation notes.** `handlers/symbols/find_all_symbols.rs` follows the fork's
    `findAllSymbols` by its own file comment. No golden comparison is recorded for it here.

## Validation commands

Run through make from the lane's worktree (`rules/product.md`; `.claude/skills/zone-tests`).

```sh
make zone-test-one DIR=src/tools
make zone-test-one DIR=tests/tools
make check
make lines DIR=src/tools
make fmt-one DIR=src/tools/<folder>
make zone-test-status
```

`make lines` lists source files over 150 lines as formatted, test files left out (S-32); test-support files such as
`graph/test_support/graph_fixture.rs` show up and count as test files. `make fmt-one` formats one folder under
`src/` or `tests/`. Lanes never run `make fmt`: it also rewrites `kernel/` through `src/lib.rs`'s `#[path]` lines. `zone-test-one` comes from codeteam's
`zone.mk`, not from this repo's Makefile.

## Queue as of 2026-11-02

In build order, as the orchestrator set it (tools channel; `requests/tools-explore-split.md`, `tools-index-root.md`).

1. **tools-explore**: on exchange 4110e4508f, not on main. Kong holds it on K-10 until the split lands (S-32 is the
   interim reading; Bob's ruling is asked in `team/questions.md` Q-1). It integrates together with the split.
2. **tools-index-root**: index root through `select_index_root_for_call`; status reads `last_indexed_at`; repoint
   `is_test_file`. Its lead is running (2026-11-02 22:5x). It goes before the split because both change
   `handlers/explore/build_explore_blast.rs`.
3. **tools-explore-split**: split the eleven explore files to 150 lines as formatted.
4. **tools-explore-session**: wire `ExploreTool::call_in_session` to the session slot, record completed emissions.
5. **tools-status-changes**: the pending-changes line through `crate::sync::changes_since_index` (requested
   2026-11-02 18:17; `ChangeCounts` exists as a struct, unused by the handler today).
6. **tools-deprioritize**: `crate::extract::load_deprioritize_patterns(root)` where the fork's ranking reads
   deprioritize, in search and explore scoring (requested 2026-11-02 18:57; `team/settled.md` S-10). The loader is on
   main (`src/extract/project_config/load_deprioritize_patterns.rs`).
7. **The remaining handlers** (`tools-handlers.md`, items 4 and 5): `tools-grep`, `tools-blast` (blast, diff,
   focus, render), `tools-orphans`, `tools-suspects`, and `tools-fresh` with the sync lane's freshness feature.
