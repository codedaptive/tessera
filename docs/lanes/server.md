# Server lane (`crates/{host-lock,server-core,server-host}/src`, `crates/{cli,cli-botlink,cli-host,cli-index,cli-nav,cli-support}/src`)

## Purpose

The server lane supplies Tessera's MCP transport, session policy and command-line entry points.
It connects an agent's newline-delimited JSON-RPC session to indexed projects and to the separate
index builder. It does not implement graph queries, parsing, resolution or index writes.

This is a current-state guide, not a declaration of full fork or server-spec parity.
The product contract is `docs/SPEC-codegraph-server-2026-10-30.md`; mission and exceptions are in
`docs/MISSION-tessera-2026-10-30.md` and `docs/RULINGS.md`.

## Boundary

- **Owns:** `crates/{host-lock,server-core,server-host}/src/`, `crates/{cli,cli-botlink,cli-host,cli-index,cli-nav,cli-support}/src/`, `crates/tessera/tests/server/`, `crates/tessera/tests/cli/`; since TS-WALLS (Bob, 2026-11-20) also `crates/cli/`, `crates/tessera/src/`, `crates/tessera/Cargo.toml`, `crates/tessera/tests/validation/main.rs`, `crates/tessera/tests/validation/install_check.rs` and `crates/tessera/tests/validation/server/`.
- **Tools seam:** `server::protocol::Tool` supplies a descriptor and handler; the tools lane supplies
  the registry and concrete indexed-project handles. Session admission and listing belong here.
- **Builder seam:** `server::builder::ProjectBuilder` is the server-facing interface; the concrete
  adapter delegates to `sync::BuilderClient`. Queues, watchers, copying and index writes belong to sync.
- **Storage seam:** server project handles are shared read-side resources, not database writers.
  Store and search implementation details stay with their owning lanes.
- **Shared policy:** repository discovery and path operations use `crates/shared/src/git/`.
- **Outside this lane:** crate-root configuration, the vendored kernel, installation and harness
  deployment. The harness supplies focus and deploys the optional hook; the server is not codeteam-specific.

## Public surface

The module bridges, `crates/server-host/src/lib.rs` and `crates/cli/src/lib.rs`, are the export maps.
The useful seams are deliberately smaller than the list of implementation files:

- `protocol::{Session, serve_lines}`: one session's JSON-RPC dispatch and line transport.
- `protocol::{Tool, ToolRegistry, ToolCall, SessionCall, ToolResult}`: tools register implementations of `Tool`;
  `ToolCall` carries guarded arguments, absolute project path, anchor, focus and shared project table.
  `SessionCall` separately carries borrowed opaque session state, trusted builder presence, the session's
  own `ToolAllowlist`, an optional fresh-sync handle and an optional CLI index root.
- `protocol::{FreshSync, FreshSyncError}`: the handle a tool uses to have a root synced on demand (`sync_now`,
  or `sync_within` to return by a bound when the handle can race its sync), or to have named root-relative paths
  synced and get the builder's `PathsSync` (`sync_paths`: accepted, refused with reasons, and how many files were
  added, changed or removed; the default answers `NoBuilder`), and why it did not sync.
- `engine::Engine`: registry, open projects and optional builder shared by sessions.
- `projects::{OpenProjects, ProjectOpener, ProjectHandle}`: open-on-demand table and handle contract.
  `ProjectHandle::root` identifies the canonical root; dropping the last reference closes the handle.
- `builder::{ProjectBuilder, BuilderOnDemand, BuilderFreshSync}`: `ensure`, `freshness`, `run_maintenance`, `sync`,
  `sync_paths`, `seed`, `release`, `stop`; `release` and `stop` return no outcome. `sync_paths` answers `None` by
  default; `BuilderOnDemand` sends it to `BuilderClient::sync_paths` and waits with no timeout, as `sync` does.
  `BuilderFreshSync` lends a shared `ProjectBuilder` to a tool as its `FreshSync`; `sync_now` and `sync_paths`
  translate the builder's answer (no builder is `NoBuilder`, a held writer lock is `LockContended`, any other error
  is `Failed`; a `sync_paths` answer passes through unchanged); its `sync_within` runs the sync on its own thread and
  answers `Failed` when the builder has not answered by the bound, leaving the sync running on the builder. The
  adapter starts sync's client lazily, not during MCP initialization.
- `anchor::{resolve_repo_anchor, session_call_guard}`: launch-root discovery and required-path guard.
- `anchor::{nearest_index_root, select_index_root_for_call}`: shared schema-aware index discovery and
  builder-aware selection, the only copy: CLI and server selection, tool-grep and tool-support use this public
  server helper. The unsafe index-root refusal is `::shared::unsafe_index_root_reason`
  (crates/shared/src/sensitive_path/), which cli-index's `run_init` and `run_index` call (#8476).
- `focus::{normalise_focus_args, session_focus_entries}`: launch validation and stored session focus.
- `allowlist::ToolAllowlist`: per-session listing and call policy, not tool implementation.
- `daemon::{Daemon, ServerPaths, ClientHello}`, `control::request_project_release`, `control::request_project_sync`
  and `control::request_project_seed`: local shared server lifecycle, session handshake, and the external
  project-release, sync and seed requests (the last two a CLI's `codegraph/indexWrite`).
- `server_host::proxy::{reach_server, ReachFailure, connect_with_hello_line}`, `server_host::control::call_tool` and
  `cli_support::{command_state_dir, ask_server_tool}`: how a CLI command reaches the server and sends its tool call
  as `codegraph/cliToolCall` on the control connection.
- `daemon::{InstallStamp, install_changed_reason, install_changed_line, install_check_interval, wait_for_stop_signal}`:
  the install check (see "Install check"); `wait_for_stop_signal(requested)` also returns when `requested` gives a
  stop reason. Its signal handler and every normal return restore `SIG_DFL` for SIGTERM and SIGINT; once
  restored, another such signal during shutdown terminates the process.
- `hook::run_worktree_hook` and `cli::worktree_hook_command`: hook decision transport and command wrapper.
- `cli_host::prompt_hook_command(args, cwd, input: &mut dyn Read, glyphs, out, err) -> i32`: the hidden Claude Code
  `UserPromptSubmit` hook (fork `codegraph.ts` :1694 at 4fdda779). `cli::run` dispatches `tessera prompt-hook` to it
  (`run_prompt_hook`), passing stdin, or an empty reader when stdin is a terminal (the fork's `isTTY` check, :1701). Context comes only through store's location API, tools'
  `handle_explore`, graph's `SymbolLookupHost` and search's `extract_prose_candidates`. Its one write is the segment
  vocab heal (store's `heal_segment_vocab_if_empty`), under host-lock's `writer.pid`, taken without waiting.
- `cli_host::project_command(args, cwd, env: &ServeEnv, glyphs, out, err) -> i32`: `project
  list|seed|register|pin|unpin|remove` on the project registry of the state dir (fork `extension.ts` :35-72 and
  `worktree-lifecycle/cli.ts` at 4fdda779; `seed` as the fork's later `cli.ts` :97-155). `seed <path>` seeds from the
  nearest indexed sibling through the running server's builder (`control::request_project_seed`), else through a
  builder it starts as `env.builder_program`; exit 0 indexed, 3 no sibling, 1 failed.
  `cli::run` dispatches `tessera project` to it (`run_project.rs`, with an empty directory when the working directory
  cannot be read). Help goes to `out` with 0, a parse failure to `err` with 1, both before the state dir is read.
- `cli::{run, parse_serve_args, serve_command, ServeOptions, ServeEnv, ServeMode}`: executable dispatch,
  launch options and injectable process environment. `ServeEnv::from_process` reads the real mode policy.
- `cli::run_cwd_command(command, args, cwd, glyphs, out, err) -> Option<i32>`: the working-directory commands
  (`status`, `checkpoint`, `unlock`, `version` and its flag spellings, `grep`, `blast`, `suspects`, `orphans`,
  `implementations`, `cycles`, `explore`, `context`) run on a given directory and streams; `None` for any other word.
  `cli::run` calls it with the process's directory, stdout and stderr. `version` prints `<version> (<commit>)`, the
  commit from `crates/cli-index/build.rs` (`TESSERA_BUILD_COMMIT`, else `git rev-parse --short=12 HEAD`, else
  `unknown`).
- `cli_host::{install_command, uninstall_command, InstallEnv}`: `install` places the binary at
  `~/.local/bin/<PROGRAM_NAME>` and no link, and wires the skills and the `codegraph` MCP entry into the detected
  claude, codex and cursor. It retires a link an earlier install recorded, and an old binary an earlier install
  recorded at another path, each by uninstall's rules: removed and dropped from the record only while it is still
  what install placed; a changed or foreign file is left and keeps its record. An old binary stays while a recorded
  MCP entry still runs it, or when this run placed no binary. `--short-name` is gone. `uninstall` removes exactly
  what `install.json` in the state dir records. `cli::run` routes both words
  to `cli::run_install(command, args, out, err) -> i32`, which reads the process's environment, terminal and stdin.
- `cli::index_maintenance_command`: injectable init/uninit/index/sync dispatch, using store's initialization
  and directory APIs and sync's complete project build/discard/sync entry points. CLI does not compose
  low-level indexers or search sidecars. `writer::with_rebuild_locks` fences full index recreation by project
  root. The CLI uses the crate-internal `writer::*_at_database` and `*_at_path` forms, which tie `rebuild.pid`,
  `writer.pid` and the identity check to the one selected database file (S-30).
- `cli_host::{grep_command, blast_command, suspects_command, orphans_command}(args, cwd, glyphs, out, err) -> i32`:
  the CLI forms of the grep, blast, suspects and orphans tools (`crates/cli-host/src/tool_forms/`). Blast and
  suspects answer through `handle_blast` and `handle_suspects` on an `IndexedProject`; orphans refuses a missing or
  empty `--base` with tools' `base_required` line before any index is looked for, then answers through tools'
  `orphans_text`, a failed store read as `✗ <message>`; grep calls `grep_index` and the grep formatters, since the
  CLI's exit codes must tell a bad pattern, a bad scope and zero hits apart. Blast, suspects and orphans open the
  nearest index at or above `--path` (default the working directory); blast and orphans drop a nested git
  repository its index does not cover (`open_tool_form_project`). Grep with `--path` opens that root only, with no
  upward walk; without it, the nearest index at or above the working directory. Arguments are parsed
  commander-style; failures are one `✗` or `error:` line on
  stderr and exit 1, except that a grep argument error also prints grep's two usage lines after it.
- Partial folders in the CLI: the commands listed below carry tools' sign, since the CLI has no detector of its own;
  they ask tool-support's `is_partial_folder`, `is_outside_folder` and `outside_folder_text` and write
  `PARTIAL_INDEX_SIGN`. From a partial (sparse) folder, a successful text answer ends with the sign after a blank
  line on its own stream; a JSON answer gets the sign on stderr, so stdout stays parseable; an error or exit 1 never
  carries it. `write_partial_index_sign(answer, json, out, err)` (cli-support) writes it. Its callers are
  `signed_answer` (cli-nav `nav_commands/signed_answer.rs`: `node`, `query`, `implementations`, `callers`, `callees`
  and `impact`, after a clean close with status 0),
  `context_command`, `write_grep_answer` (a zero-hit answer's sign follows the note on stderr), and
  `write_tool_form_result` (`blast`, `orphans`) and `write_suspects_result` (`suspects`), which take a last content
  item equal to `PARTIAL_INDEX_SIGN` (added by tool-support's `append_partial_index_sign`) off the result and write it
  through `write_partial_index_sign`, placed by the command's JSON mode. `explore` and `files` write
  `PARTIAL_INDEX_SIGN` themselves, and the prompt hook's explore text carries it in front, since the hook's cap cuts
  the end. `checkpoint` carries no sign. `node --json` gives no outside-folder text, only
  `indexed: false`. A `files --filter` outside the folder answers `outside_folder_text` (exit 0); a grep `--in`
  outside it prints `✗ ` and `outside_folder_text`, exit 1; a graph command's `--file` that matches no definition
  gives `file_miss_note_text`, which for a file outside the folder gives `outside_folder_text` and says every
  definition of the symbol is shown instead.

## Current serve wiring

1. `crates/cli/src/run.rs` supplies `tools::registry::tool_registry()` to `serve_command` and sets
   `ServeEnv::builder_program` to the current executable. The registry registers the tools the tools
   lane has served so far (the list is `docs/lanes/tools.md`, "Tools served"); a tool is served only once tools registers it.
2. `crates/cli-host/src/serve_engine.rs` builds `OpenProjects` with `tools::project::open_indexed_project` and,
   given a state dir, sets the table's pin check (`server_host::pinned_open::root_is_pinned` on that state dir's
   registry), so the idle close keeps a pinned root in every engine: the machine server's, the in-process
   fallback's and a direct session's (fork tools.ts:3059 has no mode gate). A direct session whose state dir
   cannot be named (a relative `CODEGRAPH_STATE_DIR`) has no pin check. Only the machine server opens pinned
   projects ahead of a call.
   That opener supplies the tools lane's `IndexedProject`, not the server's test stand-in.
3. `crates/cli-host/src/serve_builder.rs` supplies `BuilderOnDemand` when a builder executable and usable state
   directory are available. It runs the executable's `builder` command through sync's `BuilderClient`.
4. A registered tool call first passes the path/anchor guard and allowlist check. The session asks
   the builder to ensure the project before invoking the handler, unless the anchor refuses the selected index
   (then it takes no builder hold). The handler chooses the index root
   and uses the shared project table; the server does not open a default project at initialization.
5. The engine's project-release hook delegates released roots to the builder. Direct-session and
   machine-server shutdown run `Engine::stop` (server-shutdown-freshness):
   - It closes the engine's projects and ends every status change-count measurement together
     (`crate::sync::end_freshness_measurements`, fork engine.ts:203-221), and returns only when both
     have finished.
   - The builder is stopped after that, by whoever owns it (`serve_direct`, `run_server_process`).
   - The detached server watches both stops with an 8 s backstop, including a hung freshness-worker join or builder
     supervisor join. On timeout it attempts to write `[CodeGraph daemon] Shutdown did not finish within 8000ms; exiting anyway.`
     to stderr (`<state>/server.log`) and exits 0. A later server can clear a stale lock and reuse a stale socket path,
     subject to the usual takeover and filesystem checks. Eight seconds exceeds the builder client's 5 s stop wait
     and is shorter than `daemon --stop`'s 10 s wait; scheduling and earlier shutdown work also take time. The fork's
     proxy uses 20 s (15 s worker-start settle + 5 s); Tessera has no query worker pool (S-66).
   - A concurrent second `Daemon::stop` returns at once without waiting for the first.
   - Every lib unit test that stops a daemon or engine holds `crate::sync::measurement_test_lock()` as
     its first statement, never inside a helper; the lock is not reentrant.
   - `Daemon::stop` stops the pinned opener, then joins the housekeeping timer, before the clients and the engine.
     The fork stops both too, in the other order (engine.ts:291 the timer, :294 the opener). An opener pass still waiting on the builder's `ensure` is never
     joined; its open then finds the table closed and `Engine::open_pinned` releases the builder's hold
     (server-project-pinned; the order is Orc #11707, which moved this from sync-pinned-open to the server lane).
     The HTTP listener stops after the socket clients are closed and before the engine: its accept loop is joined,
     so its port is closed, and its connections are shut (`HttpListener::stop`).

Direct mode and the detached machine server use this builder wiring. The proxy's ordinary
in-process fallback uses indexed projects **without** starting another builder. A state-directory
configuration failure instead falls back to `serve_direct`, which uses direct mode's builder policy.
An injected `ServeEnv` without `builder_program` serves existing indexes without starting a builder.

## Commands and modes

These are the commands dispatched by `cli::run`, not every command the fork or mission names:

| Command | Current behavior |
|---|---|
| `tessera --help` / `-h` / `help [command]` | `--help`, `-h` and bare `help` print `cli_support::program_help()` on stdout (commander's program help of fork 4fdda779 at width 80, byte for byte, for the commands listed by it: the shipped commands plus `orphans`; usage line from `PROGRAM_NAME`; the text already ends in a newline), exit 0, or 1 when stdout refuses the write; `help <cmd>` runs `<cmd> --help` (server-cli-program-help, with Orc's dispatcher arms). |
| `tessera serve --mcp` | Agent-facing stdio session, normally a proxy to the local machine server. |
| `tessera serve` | Writes explanatory configuration/tool text to stderr and returns 0. |
| `tessera daemon` / `tessera daemons` | Reports the server, with an `http:` line: `http://127.0.0.1:<port>/mcp` when the recorded port answers with this server's pid, else why sessions use the socket (no port recorded, the record unreadable, nothing listening, or the port held by another program); `--stop` requests a verified stop. |
| `tessera builder` | Runs the sync lane's builder process over stdio until stdin closes. |
| `tessera botlink ping\|list\|call\|rpc` | One local MCP operation per process, over the socket or with `--http [<url>]` over the server's MCP HTTP port; JSON output, no banner. |
| `tessera worktree-hook` | Reads a hook payload and emits one JSON line or nothing; exit 0. |
| `tessera prompt-hook` (hidden) | Reads the `{prompt, cwd}` payload; for a structural prompt with an index in reach prints a `<codegraph_context>` block (explore answer, capped at 9,000 UTF-16 units, or a sub-project `projectPath` nudge), else nothing; from a partial folder the explore answer starts with `PARTIAL_INDEX_SIGN` and a blank line, so the cap never cuts it; exit 0 on every failure. `-h`/`--help` print commander's help; an unknown option or an argument exits 1. |
| `tessera project list\|seed\|register\|pin\|unpin\|remove` | `list [-j]` prints the registered projects (JSON or one text line each); `register <folder> --base <base> [--kind overlay\|index]` registers a folder over a base, as an overlay unless `--kind index`, and never pins it; a refusal from the registry (another kind or base already recorded) is printed as given, with exit 1; `seed <path>` seeds the worktree from its nearest indexed sibling through the server's builder when a server runs, else its own builder (exit 0 indexed, 3 no sibling, 1 failed); `pin <path>` registers the index root and sets its pinned bit; `unpin <path>` clears it; `remove <path>` unregisters and deletes nothing. A path that does not exist is refused by `pin` with exit 1, and one that is not a folder by `seed`; an unregistered path to `unpin` or `remove` is an info line, exit 0. |
| `tessera init [path]` | Creates and indexes that exact project by default; `--index` is an accepted no-op. |
| `tessera index [path]` | Recreates the full index; an explicit uninitialized path is refused, never redirected to its parent. |
| `tessera sync [path]` | Reconciles the selected project incrementally; `--quiet` suppresses ordinary output and errors. |
| `tessera uninit [path]` | Confirms, then removes the selected data directory and its owned git sync-hook blocks; `--force` skips confirmation. |
| `tessera node\|files\|callers\|callees\|impact` | The fork's navigation commands (server-cli-nav) over the tools entries, with commander's flags; `node -f <file> --symbols-only -j`/`--json` (S-638 G1) prints one JSON object `{path, indexed, symbols: [{name, kind, qualifiedName, startLine, endLine}]}`: every symbol of the file except file, import and export nodes, in start-line order, no row cap (`--limit`/`--offset` ignored); the file is looked up as the text form does; no match gives `indexed: false` and `[]`, exit 0; several matches exit 1; `--json` without a file or `--symbols-only` exits 1; node's help and its text form are the fork's, unchanged, except that from a partial folder `node` (text, and `--json` on stderr) and `files` (text, and `--json` on stderr) end with `PARTIAL_INDEX_SIGN`, and a `files --filter` that matches nothing outside the folder prints `outside_folder_text`; numeric flags give the fork's result for every input (S-45); `-h`/`--help` print commander's help on stdout, exit 0. |
| `tessera implementations <symbol>` | The fork's `implementations` (server-cli-implementations, fork `codegraph.ts` 4fdda779:2898-3006) through `cli_nav::nav_commands::implementations_command` over graph's `build_type_hierarchy(.., false)` and `is_test_code`: each definition's subtypes with relation, location and `[test]`/`[synthesized]` tags; `-p`, `-f`/`--file`, `-d`/`--depth` (1-6, default 1), `-j`/`--json`; an unknown symbol or a non-type is an info line, exit 0; uninitialized or failure exit 1. With `--file`, a miss outside a partial folder gets the outside-folder note (`file_miss_note_text`): `outside_folder_text`, then `Showing all definitions of "<symbol>" instead.`; a miss inside it gets the no-match note. From a partial folder an exit-0 answer carries the sign through `signed_answer`. |
| `tessera cycles [path] [-j, --json]` | The fork's `cycles` (server-cli-cycles, fork 4fdda779 `src/bin/codegraph.ts:3148-3199`) over graph's `find_circular_dependencies`: groups of files that import each other, at most 12 files shown per group (`--json` prints `{count, cycles}` with all of them); "No circular imports found" exits 0, any cycle exits 1 after the whole report, a project without an index exits 1 with "CodeGraph not initialized in <path>", and a failed open, read or close exits 1 with "cycles failed: <msg>", both on stderr. Entry `cli_nav::nav_commands::cycles_command`. |
| `tessera status [path]` | The fork's status (4fdda779) over the store's counts, WAL size and heal threshold, and the unbounded inline change count (`count_changes_since_index`); `-j`/`--json` prints one JSON line; the Backend line and `backend` value use the MCP status's Tessera wording (known-differences row 10); the Journal line and `journalMode` print `wal` without reading the mode in effect; `--strict` is not accepted. The JSON shows every key of the fork's, including `parsedFilesByLanguage` and `unparsedLanguages`. Not shown yet: in text, the build stamps, index state, re-index advice, framework changes, health and parsed counts; "Index is up to date" does not yet check health. |
| `tessera checkpoint [path] [--fresh] [-j, --json]` | The fork's `checkpoint` (server-cli-checkpoint, fork 4fdda779 `src/extensions/host/fresh/cli.ts` `runCheckpointCommand`) over tools' checkpoint; exit 0 fresh, 3 not fresh, 1 on error. `--fresh` routes each sync to a running server's builder (`codegraph/indexWrite`), and syncs in process under the writer lock (S-131, S-135) when none answers or it does not route the sync, including a root the builder does not hold (S-139); while another writer holds that lock it retries to the bound and exits 3. |
| `tessera explore <query...> [-p] [--max-files <n>]` | The fork's `explore` (server-cli-explore, fork 4fdda779 `codegraph.ts:1586`): `cli_nav::explore_commands::explore_command` prints tools' `handle_explore` answer (no session, so `codegraph_node` is not offered as a follow-up, as the fork's default surface); exit 1 on an error answer; from a partial folder a non-error answer ends with `PARTIAL_INDEX_SIGN` after a blank line. A NaN `--max-files` is left out (the handler's default). `--fresh`/`--checkpoint` are not served (unknown option), as for `query`. |
| `tessera context <task...> [-p] [-f markdown\|json] [-n <max-nodes>] [--no-code]` | The fork's `context` (fork `codegraph.ts:1631`, `ContextBuilder.buildContext` `context/index.ts:284`): `context_command` composes tools' `find_relevant_context`, `build_task_context` (code from `node_code`) and the markdown or JSON formatter, with the call-paths section and, on low confidence, the low-confidence note. |
| `tessera affected [files...] [-p] [--stdin] [-d <depth>] [-f <glob>] [-j] [-q]` | The fork's `affected` (fork `codegraph.ts:3018`): `affected_command` (takes stdin for `--stdin`) normalizes the paths, walks graph's `get_file_dependents` breadth-first to `--depth` (default 5; NaN unbounded), and keeps `shared::is_test_path` files or the `--filter` glob's (globset, with picomatch's rewriting; extglobs and `!` negation are not supported). |

`init` accepts `-f`/`--force`, `-v`/`--verbose`, `-y`/`--yes` and legacy `-i`/`--index`.
`index` accepts `-f`/`--force`, `-q`/`--quiet` and `-v`/`--verbose`; quiet wins over verbose
but does not hide admission/release refusals. Init and index refuse a filesystem root, home or a parent
of home unless forced. Init repairs an empty or schema-less database but leaves proven foreign bytes alone.
Bare `index`, `sync` and `uninit` walk upward through the schema-aware shared root helper; init and
explicit index paths never do; bare `status` and `checkpoint` walk upward the same way.
`--color`/`--no-color` are stripped from any argv position for every command before dispatch (fork `codegraph.ts:176`); no
ANSI is written and `NO_COLOR`/`FORCE_COLOR` are ignored.

`query` is dispatched (server-cli-nav-entries, fork `codegraph.ts` 4fdda779:1493):
- **The search.** It runs `search_nodes_js_limit(search, kinds, parseInt(--limit || 10) + 1)`. Generated files come last, and the list is cut at the limit.
- **`--json`.** It prints `search_results_json` on stdout and the truncation line on stderr. A search error prints `Search failed: <msg>` and exits 1.
- **An unknown `--kind`** searches the text's `kind:` filters when it has any. Otherwise it answers no results (S-68).
- **A refused limit with an unknown `--kind`.** With no text kind, a NaN or Infinity limit is an ignored test carrying the fork's `Search failed: datatype mismatch` until tools-search-raw-kind.

`node --offset` passes `parseInt` to `handle_node_js_offset`, Infinity included (`offset Infinity is past the end`).

An MCP number beyond f64 (an `offset` of `1e400`) is a JSON-RPC parse error, known difference 16 (S-70). server-node-offset-wire is dropped. The offline proxy's silence on an unparsable line is server-offline-proxy-parse-reply (#5887).

`codegraph callers` lists each caller at its call-site lines (server-cli-callers-call-sites, fork 4fdda779
`codegraph.ts:2642-2690`):
- **Text rows.** Up to 10 call-site lines, then `, +N more` (`format_call_site_lines(&call_site_lines(..), 10)` over the row's own edges from `GraphTraverser::get_call_sites`). A row shows the declaration line when no edge has a line.
- **Self-calls.** A symbol that calls itself is a row of its own, marked ` (calls itself)` before any ` [kinds]` bracket.
- **Callees.** `codegraph callees` keeps each callee's declaration line.
- **`--json` rows.** Every row, in `definitions[].<direction>` and in the top-level union, is the cliNode fields plus `relationships`, `lines` (every call-site line, uncapped) and `recursive`.
- **Edges.** Rows carry no `edges`. Each site's edge is in `definitions[].edges`, filtered to the rows shown (K-40).
- **The union.** Its `lines` and `recursive` combine every definition.
- **Unlinked callers.** When a definition shows no callers, the text answer ends with a blank line and the MCP
  callers answer's note on failed references with the definitions' name (`unlinked_reference_sites`,
  `unlinked_callers_note` from tool-support); none when no failed reference carries it. Not in `--json`.
- **Unchanged.** Impact.

Full index holds `rebuild.pid`, asks the existing machine server to release the canonical project root,
then takes `writer.pid` through owner discard/build. No server is stopped. Failed release confirmation
refuses recreation; owned-lock cleanup is attempted on normal/error returns and is best effort. Init and sync take the
writer slot for their work. Init/index supervise owner progress and database/WAL changes, abort on parent
or host loss, and stop/join the watches when work ends; sync has no additional command supervisor.

Init calls watch fallback in both new and already-initialized paths. When watching is disabled it offers
owner-installed git sync hooks; `--yes` chooses hooks without prompting. Uninit removes only owned hook
blocks and preserves unrelated user content. The noninteractive uninit confirmation cancels at EOF.

`serve` accepts `--mcp`, `-p`/`--path`, repeatable `--focus`, and `--no-watch`.
Relative launch paths resolve against the process working directory; absent `-p`, that directory
is the launch directory. Invalid options or focus fail before a session starts.
Interactive stdin prints an explanation rather than waiting for MCP traffic.
`--no-watch` is accepted but has no effect; it does not disable sync's builder-side watchers.

The real environment selects `ServeMode::Server` first for truthy `CODEGRAPH_DAEMON_INTERNAL`,
otherwise `ServeMode::Direct` for truthy `CODEGRAPH_NO_DAEMON`, otherwise `ServeMode::Proxy`.
Here truthy means nonempty, not `0`, and not case-insensitive `false`.
The machine server is detached and serves multiple sessions over a Unix socket and, on the port recorded in
`<state>/http-port`, over MCP streamable HTTP on 127.0.0.1; its lock scopes
uniqueness to the user state directory, not globally across all possible state directories.

### Environment knobs

`crates/cli-support/src/serve_env_from_process.rs` records the serving inputs; `crates/cli-support/src/glyphs_for_terminal.rs`
reads terminal inputs separately through `crates/cli-support/src/supports_unicode.rs`. Timing parsers own their defaults and bounds.

| Input | Purpose |
|---|---|
| `CODEGRAPH_STATE_DIR`, `XDG_STATE_HOME`, `HOME` | Explicit state directory; else `$XDG_STATE_HOME/tessera` when absolute; else `~/.local/state/tessera`. |
| `CODEGRAPH_MCP_TOOLS` | Launcher's tool allowlist, carried in the client hello. |
| `CODEGRAPH_PROJECT_IDLE_TIMEOUT_MS` | Project idle close; default 10 minutes, zero disables idle close. No engine idle-closes a pinned root (`tessera project pin`): the machine server, the proxy's in-process fallback and a direct session alike (a direct session whose state dir cannot be named has no pin check). |
| `CODEGRAPH_HOUSEKEEPING_INTERVAL_MS` | Machine server's housekeeping pass; default 60 s, zero runs no timer pass (fork `resolveHousekeepingIntervalMs`, teardown.ts:162-168). Read from the process env in `Daemon::start`, not through `ServeEnv`. With a builder, the start-up pinned-open pass still runs; a later pin waits for the next start. |
| `CODEGRAPH_HOST_PPID`, `CODEGRAPH_PPID_POLL_MS` | Host identity and parent-watch interval; zero interval disables it. |
| `CODEGRAPH_DAEMON_CLIENT_SWEEP_MS` | Dead-client sweep interval; zero disables it. |
| `CODEGRAPH_DAEMON_INSTALL_CHECK_MS` | Install check interval; default 30 s, zero disables it (fork `resolveInstallCheckMs`, `daemon.ts:992-997`). |
| `CODEGRAPH_STARTUP_HANDSHAKE_TIMEOUT_MS` | First-byte alarm; zero disables it. |
| `CODEGRAPH_NO_WATCHDOG`, `CODEGRAPH_WATCHDOG_TIMEOUT_MS` | Liveness-watchdog disable and stall timeout. |
| `CODEGRAPH_DAEMON_RETRY_MS`, `CODEGRAPH_DAEMON_RETRY_MAX_MS` | Proxy reconnection backoff; zero base disables retry. |
| `CODEGRAPH_ASCII=1`, `CODEGRAPH_UNICODE=1` | Terminal glyph selection; ASCII takes precedence. |
| `CODEGRAPH_NO_PROMPT_HOOK=1`, `CODEGRAPH_PROMPT_HOOK=0` | Turn `prompt-hook` into a no-op (read by the command itself, not `ServeEnv`). |

## Session, anchor, focus and handle lifecycle

- `initialize` resolves no project and opens no database; client `rootUri` does not select a default.
  The protocol handles `tools/list`, `tools/call`, `ping`, empty resource/prompt probes and the
  separate `codegraph/releaseProject`, `codegraph/indexWrite` and `codegraph/cliToolCall` control methods.
  Notifications receive no reply. `codegraph/cliToolCall {name, arguments, launchDir, indexRoot}` is answered only on
  the codegraph CLI's control connection (hello `control: 1`, no `launchDir`). The anchor comes from `launchDir`, and
  the call takes the tools/call path. `indexRoot`, the command's chosen index root (spec rule 39), goes to the seed
  gate and the tool's `SessionCall.cli_index_root` in place of the server's own selection. It never appears in
  `tools/list`.
  `codegraph/indexWrite` is a control request, CLI hello only: it is answered only on the codegraph CLI's control
  connection (a hello with `control: 1` and no `launchDir`); any other session gets InvalidRequest
  "codegraph/indexWrite is only for the codegraph CLI". `codegraph/indexWrite {op, root}` routes `op:"sync"` and `op:"seed"` to the engine's builder. A sync answers
  `{routed:true, result:{filesChanged}}`, a seed `{routed:true, result:<SeedOutcome>}` (a failed seed too);
  `{routed:false, reason}` (no builder, builder not running, a sync of a root the builder does not hold, or another op); or an error whose `data.errorName` is `LockUnavailableError` for a held lock and `Error` for any other sync failure; invalid params and the control refusal carry no `data`.
- Every tool call requires nonblank string `projectPath`. Missing/invalid paths and outside-anchor
  paths produce guidance as tool text rather than throwing an access-control exception.
  Unknown tool names are rejected before this guard, so the rule does not invent missing handlers.
- Relative call paths resolve against the session's launch directory, never the detached server's cwd.
  Git sessions admit their repository and its linked worktrees; outside git, the launch directory
  and descendants form the boundary. An unrelated or nested repository is not admitted as that repo.
- Focus entries are repo-relative, normalized and checked before launch; absolute paths and escapes
  are refused. Stored focus deduplicates entries, and `.` means no restriction. `ToolCall` carries it
  to the handler; finding/impact-specific filtering and presentation belong to the tools lane.
  An index still covers its whole worktree. Focus is not a smaller index or another repo anchor.
- Wire arguments cannot supply the internal session focus/tools/explore-state values: the session strips
  `__cgSessionFocus`, `__cgSessionTools` and `_cgExploreSession`, and substitutes its guarded absolute
  `projectPath` before dispatch. Trusted session state and builder presence do not come from wire arguments.
- Without an explicit allowlist, default tools are listed and every registered tool is callable.
  An explicit allowlist replaces the listing and restricts calls to named short tool names.
  A proxy sends its own launcher's value, not the environment of whichever client started the server.
- `OpenProjects::open` keys canonical roots and serializes first opens. Calls share handles across
  sessions. Idle close skips handles still used by calls and, once `set_pin_check` is set (`serve_engine`
  sets it in every engine with a state dir), pinned roots; the check runs outside the table lock and its answer is recorded on the
  row for `next_due`. No fixed open-project count cap is applied.
- `OpenProjects::release` removes the table entry, waits for existing users of that handle, then
  invokes its release hook, even if the root was not in the table. Another call may open a new handle.
  `codegraph/releaseProject` replies after release returns and is not checked against a session anchor.
  `codegraph/indexWrite`, on the CLI's control connection, replies when the sync or seed is done and its root is not checked against an anchor either.

### Trusted tool-session context

`server::protocol::SessionCall` is a borrowed, in-process context, separate from the unchanged `ToolCall`:

```rust
pub struct SessionCall<'a> {
    pub session_state: &'a std::sync::Mutex<Option<Box<dyn std::any::Any + Send + Sync>>>,
    pub has_builder: bool,
    pub allowlist: &'a ToolAllowlist,
    pub fresh_sync: Option<&'a dyn FreshSync>,
    pub cli_index_root: Option<&'a std::path::Path>,
}
```

`Session::shared` initializes its owned slot once with `session_state: std::sync::Mutex::new(None)`.
All session constructors flow through `shared`. Calls borrow that same slot; sessions sharing an engine
or project table still have distinct slots. The slot is not persisted, and dropping the session drops
its stored value. The borrow prevents a context or slot reference from outliving the session.

Tools choose the stored type, lock the mutex and downcast its boxed `Any` value to read or mutate it.
The server neither knows that type nor implements explore state, eviction, recording or deduplication.
Mutex poisoning has standard-library semantics; tools choose how to handle a failed lock.

After the guard, allowlist and builder gate pass, dispatch invokes the object-safe trait method:

```rust
fn call_in_session(&self, call: &ToolCall, session: &SessionCall<'_>) -> Result<ToolResult, String>
```

Its default implementation returns `self.call(call)`, preserving existing tools and every `ToolCall`
struct literal without migration. Tools needing session state, builder presence, the session's allowlist, the
fresh-sync handle or the CLI's index root override this method.
`has_builder` is set only from `self.engine.builder.is_some()`; it reports configuration, not readiness,
and a wire argument named `has_builder` has no influence on it. `allowlist` borrows the session's own
`ToolAllowlist`, the one `tools/list` and the call guard use, never a client key or the shared registry; a tool
asks `allowlist.is_listed(name)`, the fork's `isToolServed` (S-25). `fresh_sync` is `None` from `SessionCall::new`;
`Session::tools_call` sets it with `with_fresh_sync` only when `self.engine.builder` is `Some`, as a
`BuilderFreshSync` over that builder. `FreshSync::sync_now(root)` returns the changed-file count or a
`FreshSyncError` (`LockContended`, `Failed`, `NoBuilder`). A count of 0 is not proof the root is fresh: it also
comes back, with nothing synced here, when another writer process holds the root (that process syncs it).
`sync_paths(root, paths)` returns the builder's `PathsSync` or the same errors.
`cli_index_root` is `None` from `SessionCall::new` and is set with `with_cli_index_root`. It is the index root a
`ccting` command picks (server spec rule 39: the nearest index at or above its path, or for `grep --path` that path
alone; `blast` and `orphans` also apply their nested-repo check). It is `Some` only on the CLI's control connection,
set by the server's control handler, never on an MCP session and never taken from wire arguments. A tool that finds
it `Some` answers from that root.
The tools lane owns production consumers of this context; providing the seam does not itself enable explore behavior.

The worktree hook matches `mcp__codegraph__` tools, preserves original tool-input keys and replaces
`projectPath` with the git root of the payload's `cwd`. Unexpected payloads or git failures give no
output. The command clears inherited `GIT_*` variables except `GIT_EXEC_PATH`, as settled decision
S-2 requires. It does not install hook settings or change the user's permission rules.

## Maintenance window (spec items 15-18)

`server_host::maintenance` runs the daily window.
- **When:** it falls due 24 h after the last window finished, read from `maintenance.jsonl` in the state dir at start. It runs at the first 30-minute quiet spell, or after 48 h without one (R-15).
- **What it calls:** `ProjectBuilder::run_maintenance`, which `BuilderOnDemand` sends to sync's `BuilderClient::run_maintenance`.
- **The record:** one JSON line per window in `maintenance.jsonl`, keeping the last 30, including each step's result. A failed step is recorded and the window goes on. A failed record write loses that window's line but still advances the last finish in memory, so the steps don't rerun after each quiet spell. The record never appears in tool answers.
- **Activity:** `Engine::last_call` holds the latest client activity. `serve_connection` stamps it once at connect if the client sent a hello or bytes, then on each client line (read on its own thread); replies are never stamped.
- **Lifecycle:** `Daemon::start` starts the `MaintenanceTimer` only when the engine has a builder. `Daemon::stop` stops it first: it joins an idle timer, or abandons a running builder call without writing a record.

## Housekeeping and pinned projects (server-project-pinned)

- **Pass:** release-only (fork teardown.ts:533-537 with `releaseOnly`): each held root whose directory or
  `store::location::database_path` is gone is released; then, with a builder, the idle release runs and a
  pinned-opener pass starts on its own thread (fork engine.ts:197-201). The registry sweep that tears down
  removed worktrees is sync's and is not run here.
- **Timer:** `HousekeepingTimer`, every `CODEGRAPH_HOUSEKEEPING_INTERVAL_MS`; a panic in the after-pass hook
  does not end it (teardown.ts:536). `Daemon::housekeeping_tick` runs one pass on demand.
- **Opener:** `pinned_open::PinnedOpener` (fork pinned-open.ts) opens each registry-pinned root that has an
  index, one at a time, the way a call does (`Engine::open_pinned`: builder `ensure`, then a read-only open),
  at start and after each pass; a root counts as open only when it is open and held
  (`Engine::is_pinned_open`). It never cold-builds. Pins are read only through `builder::registry`.
  `Daemon::pinned_pass` runs one pass and waits for it.

## Install check (S-83)

The machine server exits when its own binary is removed or replaced, as the fork's `checkInstall` does (fork
`4fdda779`, `src/mcp/daemon.ts:119-146, 562-596`).
- **The stamp:** `run_server_process` reads `InstallStamp::read(current_exe())` at start (device, inode, size,
  mtime, through symlinks). The check is armed only when that read succeeds (the fork's `0.0.0-unknown` guard) and
  `CODEGRAPH_DAEMON_INSTALL_CHECK_MS` is not zero.
- **The decision:** `install_changed_reason` gives `Install removed (<path> is gone)` on ENOENT or ENOTDIR, and
  `Install replaced (this daemon is v<version>)` when the stamp differs; any other read error counts as unchanged.
  A single binary cannot read the new install's version without running it, so a changed stamp stands in for the
  fork's version comparison (S-83).
- **The stop:** `Daemon::check_install_every` records the first change, and `wait_for_stop_signal(requested)` returns
  "install changed" with SIGTERM/SIGINT defaults restored; the server stops under the same 8 s backstop and writes
  `install_changed_line`, the fork's
  `[CodeGraph daemon] <reason>; exiting so the next session starts a server from the current install.` The line is
  written only when the install change ended the wait, not for a change recorded just after a signal.
- **Interlock:** `Daemon::stop` sets its stop flag under the install-change lock, and the checker records only under
  that lock with the flag clear, so no change is recorded once stop has begun (the fork's `if (this.stopping)`).

## Module map

Folders below are under `crates/{host-lock,server-core,server-host}/src/`; each bridge declares and re-exports the small-file pieces.

| Module | Responsibility |
|---|---|
| `allowlist/` | Default listing, short-name allowlists and refusal text. |
| `anchor/` | Repo identity, worktree admission and required-path guidance. |
| `builder/` | Server builder trait and lazy sync-client adapter. |
| `control/` | Probe server identity, judge lock holders, stop/replace and request release. |
| `daemon/` | State paths, server lock, Unix listener, client hellos, sessions and shutdown. |
| `engine/` | Shared registry/project table and optional builder. |
| `focus/` | Normalize launch focus and carry repo-relative session scope. |
| `hook/` | Fail-open PreToolUse payload decision and git-environment cleanup. |
| `instructions/` | MCP instructions supplied by initialization. |
| `lockfile/` | Exclusive creation, process identity and unchanged-snapshot stale takeover. |
| `projects/` | Shared handles, open/release/idle/shutdown, the injected pin check and release-hook notifications. |
| `protocol/` | JSON-RPC envelopes, MCP methods, tool contracts and registry dispatch. |
| `proxy/` | Find/start server, handshake, forwarding, offline fallback and reconnection. |
| `supervise/` | Startup-input alarm and liveness-watchdog backstops. |
| `writer/` | Project writer/rebuild lock records and ownership checks used by sync. |

`crates/{cli,cli-botlink,cli-host,cli-index,cli-nav,cli-support}/src/` holds the command parsers, launch modes, environment and terminal presentation;
`crates/cli-botlink/src/botlink/` holds the single-operation transports (socket and HTTP) and argument handling.
Sibling unit-test files are declared in the bridges. `crates/tessera/tests/server/` exercises session policy,
real sockets and indexed-tool serving; `crates/tessera/tests/cli/` exercises commands in process;
`crates/tessera/tests/validation/server/` holds the tests that run the built binary or a real server process (cli-install#17).

## Fork to Rust mapping (Rust only; there is one port)

These are responsibility mappings, not claims that every fork feature is registered or complete.

| Fork responsibility | Rust home |
|---|---|
| MCP session and tool dispatch | `crates/{server-core,server-host}/src/protocol/`, `crates/server-host/src/engine/` |
| Launch-root lifecycle and repo/worktree admission | `crates/server-core/src/anchor/`, `crates/shared/src/git/` |
| Session focus and tool-surface policy | `crates/server-core/src/focus/`, `crates/server-core/src/allowlist/` |
| Machine daemon, client proxy and external control | `crates/server-host/src/daemon/`, `crates/server-host/src/proxy/`, `crates/{host-lock,server-host}/src/control/` |
| Project cache and idle close | `crates/server-core/src/projects/` with the tools lane's opener |
| Housekeeping pass and pinned projects | `crates/server-host/src/housekeeping/`, `crates/server-host/src/pinned_open/`, wired in `crates/server-host/src/daemon/` |
| Lazy builder client and writer ownership | `crates/server-host/src/builder/`, `crates/host-lock/src/writer/`; builder implementation in `crates/{builder,builder-process,index,repo-state,search,watch-sync,watcher}/src/` |
| Worktree PreToolUse hook | `crates/server-host/src/hook/`, `crates/cli-host/src/worktree_hook_command.rs` |
| Prompt front-load hook (`prompt-hook`, `planFrontload` and the prompt gates of `directory.ts`) | `crates/cli-host/src/prompt_hook_command/` |
| Command dispatch and one-operation botLink | `crates/cli/src/run.rs`, `crates/cli-botlink/src/botlink/` |
| CLI forms of grep, blast, suspects and orphans | `crates/cli-host/src/tool_forms/` |

## Known differences and open points

- **No `codegraph.lock` around writes (S-73, known difference 17):** `writer.pid` and `rebuild.pid` are Tessera's
  fence. `codegraph unlock` still repairs `.codegraph/codegraph.lock` exactly as the fork's does; that, with
  `repairLock` (`repair_lock`), is `crates/cli-index/src/small_commands/` (server-cli-small). The copied-index rule
  (R-18 C4, server-lock-fork-delta) is ported.
- **No query worker pool (S-66):** tool calls run in the server process, so the fork's pool, its idle
  retirement to one worker and its 5-minute trim (query-pool.ts, query-worker.ts at 4fdda779) have no
  counterpart. The per-project idle close (`project_idle_timeout.rs`, 600 s, `CODEGRAPH_PROJECT_IDLE_TIMEOUT_MS`)
  stays as it is, except that no engine idle-closes a pinned root.
- **CLI telemetry omitted:** neither `recordIndexTelemetry` nor uninit's lifecycle event is ported, nor
  `prompt-hook`'s gate counters (`prompt-hook-gate-<outcome>`).
- **`prompt-hook`:** a prompt with neither a structural keyword nor a verified code token gets the fork's MEDIUM
  tier: the indexed symbols whose name segments match its prose words (tools' `IndexedProject::segment_matches`,
  at most 6, the fork's `getSegmentMatches` default). Before matching, the hook runs the fork's
  `healSegmentVocabIfEmpty` under `writer.pid` (mode `vocab-heal`); it answers false without waiting when another
  writer holds the lock, and the hook then injects nothing. `isStructuralPrompt` is not ported (the hook never calls
  it). A panic the hook catches still prints Rust's panic message on stderr.
- **CLI decoration, init only:** init prints in clack's frame with its phase lines, 'Linking dynamic dispatch...'
  (sync's `IndexPhase::Linking`) included; the TTY shimmer animation is not ported. Index, sync and uninit stay
  plain. Verbose output uses sync's `IndexProgress`; fork worker-lifecycle and memory lines are omitted.
- **Git sync-hook removal is implemented:** the conditional omission for a product that installs no hooks
  does not apply. Init can install owner hooks, and uninit removes their owned blocks through sync's API.
- **Unsupported-extension breakdown pending:** unsupported-only counts and the inactive guidance are
  printed. Sync's `IndexResult` now carries `files_skipped_unsupported` and `top_unsupported_extensions`
  (sync-unsupported-summary), but the CLI does not print that detail yet: `server-cli-index-summary` does.
- **Ignored-repository offer pending:** `offerIndexIgnoredRepos`, its config-writing prompt and re-index
  are deferred to `server-cli-index-summary`, which uses extract's config writer
  (`crate::extract::add_include_ignored_patterns`). No local config writer or second repository scan
  substitutes for it.
- **Pending-reference-only sync output pending:** this phase treats `pendingRefsProcessed` as zero.
  Sync's orphan-sweep/recovery counts and their CLI lines await the owner implementation and
  `server-cli-index-summary`; ordinary changed-file sync is not a claim of pending-only recovery parity.
- **Project config:** the CLI passes `IndexOptions::default()` (`scan: None`), so sync's shared entry points
  load the project root's `codegraph.json` once per build or sync (sync-scan-config), as the builder and
  watcher do. The CLI has no loader of its own (S-23).
- **Selected database, legacy identity:** CLI maintenance selects one database target and keeps the scan
  root separate. It threads that one file through discard, build, sync, supervision, locks, identity checks
  and ownership-checked cleanup. The public `writer` functions use root-based identity:
  `read_index_identity` reads `.codegraph/codegraph.db` under the project root, and the copied-index rule
  exempts a recorded root whose `.codegraph` directory or database matches that identity, as in the fork. That is
  not whole-server identity parity, which stays an open point. PID-owned cleanup keeps the existing
  ownership rules, with no stronger replacement-file guarantee. The selected-target and cleanup-drift
  proofs are deterministic tests, not a WSL run.

- **Ensure outcomes and metadata boundary:** the server-owned `ProjectBuilder` outcome propagates
  `Ready`/`Building`/`None` to session dispatch. No ensure is asked when the anchor refuses the selected index, so a
  refused outer index takes no builder hold (the fork's tools.ts:3007-3012). An already-open index held by the builder with cached
  freshness skips ensure IPC when schema-aware selection finds an initialized index, no `rebuild.pid` is present,
  and no `.git` entry intervenes between the requested path and that index's root. `Building`
  returns success-shaped guidance without running the handler, except when a decoded `rebuild.pid`
  at the outcome root has mode `rebuild`, allowing the handler to use the existing index.
  Unbuilt-directory and unseeded-worktree guidance use server-owned outcome metadata and local server
  state, exercised through `RecordingBuilder`. The production adapter
  (`crates/server-host/src/builder/project_ensure_outcome_from_sync.rs`) maps sync's `NoIndex { worktree, unbuilt }`
  to `None` with both optional notes kept: paths as sync spelled them, the unsafe reason verbatim. When
  sync sends neither, `None` can still use a local `.git` stat fallback for worktree guidance. This does
  not establish full index-selection parity or wait until a new index is ready.
- **Builder release waits a bounded time:** `BuilderClient::release`
  (`crates/builder-process/src/builder_process/builder_client_release.rs`) waits for the builder's reply at most the
  client's `stop_wait`, so shutdown does not hang on a builder that never replies; a timeout does not
  confirm that the slot was released. The external `control::request_project_release` takes its own
  timeout and applies read timeouts to server waits.
- **Load-bound tests:** `crates/tessera/tests/validation/server/server_process.rs` (each reply and each wait has a 60 s hang guard, `HANG_GUARD`) waits on a real process, so it runs in the validation group, not at landing (rule 11, R-23).
- **CLI/registry coverage:** the dispatcher implements only the commands listed above, and the production
  registry contains only status/files. Focus infrastructure and the spec do not imply unregistered tools.
- **Executable naming and remaining hint coverage:** S-6 names the executable `tessera` and retains
  `codegraph_*` MCP names. `crates/cli-host/src/serve_info_text.rs` and `crates/cli-host/src/serve_tty_text.rs` use
  `shared::PROGRAM_NAME` (`tessera`) for executable hints. The explanatory text preserves the fork's
  tool list and installation/status guidance; those hints do not imply registry or command coverage.
- **Presentation/identity:** `protocol::server_info` reports name `codegraph` and this crate's version,
  not a pinned fork version. Terminal text omits fork color escapes and selects ASCII/Unicode glyphs.
  `Cargo.toml` enables JSON insertion-order preservation; sorted object keys are not a current gap.

## Validation commands

Run narrow commands from the worktree through make. These are reference commands; this guide is not
itself a test receipt. Each completed index-command landing requires the lane's crates, its two landing test folders and `make check`.

```sh
make zone-test-one DIR=crates/<crate>        # each of host-lock, server-core, server-host, cli-support, cli-index, cli-nav, cli-host, cli-botlink
make zone-test-one DIR=crates/tessera/tests/server
make zone-test-one DIR=crates/tessera/tests/cli
make zone-test-one DIR=crates/tessera/tests/validation   # the binary-run tests; Stage 6 runs them after landing
make zone-test-status
make check
```

`crates/tessera/tests/server/serve_real_tools.rs` contains assertions for status/files against a real index and
builder startup/shutdown. `crates/tessera/tests/server/machine_server.rs` covers shared clients, idle/release and
shutdown over a socket. `crates/tessera/tests/validation/server/index_commands.rs` ports the fork's explicit-index-path,
noninteractive init and schema-less CLI/init cases, plus sync/uninit and release/hook lifecycle checks.
Sibling unit tests cover root safety, result branches, command parsing, locks and scoped watchdogs.
Their existence is not a receipt. No whole-product suite is run by the server lane.

## Doc drift

Keep the wiring and tool inventory tied to `crates/cli/src/run.rs`, `crates/cli-host/src/serve_engine.rs`,
`crates/cli-host/src/serve_builder.rs` and `crates/cli/src/registry/tool_registry.rs` when those seams change.
Update the two open points only after their owning implementations change, not from a handoff claim.
S-2's hook command and S-3's allowlist/release control request are implemented, not absent features.
S-6's executable-name policy does not make the remaining fork hints accurate.
The server spec describes the target; this guide distinguishes implemented seams from missing tools
and builder-response handling. Do not turn it into a claim of full parity or a catalog of future APIs.
