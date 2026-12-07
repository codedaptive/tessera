# CodeGraph server spec

What the server does. Bob's decisions, first written 2026-10-30. `docs/adr/` records when each later change was made and why. Sessions reach the server over HTTP or through the `serve --mcp` fallback (rules 20-22), and the launch settings below travel either way.

## Server

1. **One server per computer.** It serves any repo or directory on the machine.
2. **Databases on demand.** A database is opened when a call needs it and closed after **10 minutes** idle. There is no limit on how many are open at once.
3. **An index covers the paths its folder holds.** For a full working copy, that is the whole repo. For a sparse one, it is only the paths checked out.
   - A sparse folder registered over a base (rule 11) answers for the paths it doesn't hold from its base.
   - A sparse folder with no base leaves those paths out of its answers, as the fork leaves out files that are not on disk.

## Launch settings (headers over HTTP, flags on `serve --mcp`; rule 21)

4. **Repo anchor.** The session's launch directory fixes its repo. A call whose path is outside that repo is rejected.
5. **Focus.** `--focus <dir>` (repeatable) applies to the session and all its subagents.
   - Finding tools (search, explore, grep) default to the focus directories, and the caller can ask for the whole repo.
   - Impact tools (callers, impact, blast) always cover the whole repo, and list results outside the focus separately.

## Calls

6. **Every call needs a root path** (`projectPath`). A call without one gets: "missing argument: root path to the code you wish to query".
7. **Worktree hook** (optional, shipped with CodeGraph). A Claude Code `PreToolUse` hook on `mcp__codegraph__.*` sets `projectPath` to the working-copy root of the calling agent's `cwd`.
   - **When deployed, it always wins.**
   - **When not deployed,** callers pass the path themselves.
   - **Either way, a call on a registered folder is answered over its base.** The folder's own rows answer where it has them, its base's rows answer the rest, and the two are merged into one answer that covers the whole repo (rule 11).
8. **No security or access control** beyond the repo anchor.

## Index building

9. **One long-lived builder process with a queue**, separate from the server. It does every index write: cold builds, catch-ups after a copy, and syncs.
10. **Small syncs go ahead of cold builds** in the queue.

## Worktree indexes

11. **A folder gets its index by copy-in, or by registration over a base.**
   - **With no registered base, the first call on a worktree with no index copies one in** from a sibling worktree of the same repo, and adds it to the worktree registry. This is the worktree lifecycle already on `ours`, including cleanup when the worktree is gone and pins. Done 2 compares it with the fork.
   - **Registration.** A caller can register a folder over a *base*: another working copy of the same repo. The base's index answers for what the folder's own layer doesn't hold. A base can have a base of its own, so the folders form a stack. Registration is always explicit and never inferred from version control. codeteam registers each zone over integration (which has a full index) and each request over its zone.
   - **A registered folder has its own index or an overlay, chosen when it is registered.** Neither is a copy of another index.
     - An index holds every path the folder holds (rule 3).
     - An overlay holds only the paths that differ from the base: those that version control reports as changed since the base's revision, plus uncommitted changes, plus the paths whose scope differs from the base's (rule 11, Scope files).
   - **The overlay is built by the existing sync.** The sync reads through the base and writes only to the overlay.
   - **Merged answers.** Where a folder's own layer holds a path, including a deleted path, its rows win and the base's rows for that path are hidden. This applies all the way down the stack.
     - An edge in a base that points into a hidden row is resolved again, by name, against the merged view. It either finds where its target now is or is reported as unresolved.
     - A symbol that moved between files is matched this way, by the resolver. Version control's rename detection is not used: it knows only whole files.
     - A merged answer equals the answer from one index synced with the same changes.
   - **No mixed revisions.** A layer records the content revision of the base it was built over. When the base has moved, the layer is brought up to date before it answers.
   - **A landing folds into the base.** When a folder's changes land in its base, the base's index is synced over the paths changed between its revision and the landed one. The same write records the landed revision. Nothing is rebuilt from scratch. A zone lands in integration the same way.
   - **Scope files.** The files that set which paths a folder's index holds are the folder's `codegraph.json`, its `.gitignore` files, its `info/exclude` files and git's `core.excludesFile`. The `info/exclude` files are two in a linked worktree and one in a plain repository: the one in the folder's own git directory (`<common>/worktrees/<name>/info/exclude` for a linked worktree), which is read as the fork reads it and applies to every listed file, tracked ones included; and the common git directory's, which git applies when it lists the untracked files (fork 4fdda779 `src/extraction/index.ts:499-515`, `:567-571`, `:642-656`, `:1421`). A change to any of them made while nothing watched is seen by the folder's next catch-up or sync, even when version control does not report it, as the fork's catch-up sees it by walking the tree again under the scope it reads afresh. This holds for a folder's own index and for each layer (an overlay or a base) alike. A path the change brings into scope is indexed. A path it puts out of scope leaves the index.
     - Each index and each layer records a digest of its scope files with its revision, in the same write (rule 52). A catch-up that finds the digest changed walks the tree again under the new scope.
     - A scope file that version control reports when it changes, such as a nested `.gitignore`, may be left out of the digest.
     - An index or layer with no digest recorded, which includes every one made before the digest, reads as changed: its next catch-up walks the tree once and records one.
     - A layer whose digest changed is rebuilt by walking its folder against the base under the new scope. It holds a path the new scope brings in that the base does not hold, and a hidden marker (a deleted path, as Merged answers has it) for each base path the new scope puts out. It then answers as one index synced under that scope would.
   - **Cleanup.** When a registered folder is gone, its layer and its registration are removed, as copied indexes are.
12. **The copy comes from the indexed sibling with the nearest commit.**
13. **Standing worktrees are pinned**, so they're always open and current as the source for copies.

## Generic

14. **Nothing in CodeGraph is codeteam-specific.** codeteam supplies `--focus` from `CODETEAM_ZONE` and deploys the hook. The one exception is the session key of the tokens-saved record (rule 28).

## Maintenance

15. **The server runs a daily maintenance window.** It falls due once 24 hours have passed since the last one finished, and runs at the first moment after that when no client has made a call for 30 minutes; it also falls due at server start when the last one is more than 24 hours old. No wall-clock schedule: a machine asleep at night catches up when it wakes. If no 30-minute quiet spell comes within 48 hours of the last window, it runs anyway, still at the lowest priority (rule 16).
16. **Maintenance work goes through the builder, at the lowest priority:** behind cold builds, catch-ups and syncs (rule 10).
   - Maintenance is queued as one job per step, and the TRUNCATE step as one job per index, all at the lowest class.
   - A client call that needs the builder never queues behind maintenance. At most it waits for the one maintenance step already running.
   - Index work a step finds (a pinned worktree to bring current, rule 13) is queued as an ordinary sync job at its own class, not run inside maintenance.
17. **The work, in order:**
   - **The builder queue's done-row cleanup.** The builder keeps one cleanup function, and the window calls it. It deletes done rows only through QueueKit's own call for that, never behind the Kit's API. Where it is not wired to such a call, it deletes nothing and touches no Kit table, and done rows accumulate.
   - **A WAL TRUNCATE checkpoint on each registered index** (PersistenceKit `perform_maintenance`, stopped before VACUUM, as the WAL heal does).
   - **Removing the indexes of worktrees that are gone** (the rule 11 cleanup, done ahead of need).
   - **Bringing pinned standing worktrees current** (rule 13).
   - **Noting when a newer Moot Kit release is published,** so the `docs/MOOT-KIT-ISSUES.md` entries get rechecked.
     - The source is the tags of the Kits' published repos. The build records, for each Kit dependency, the release it was built from and the path of its checkout.
     - The step lists the tags on each checkout's `origin`, under a time bound, takes the `v<semver>` tags, and records any release newer than the built one.
     - A failure (offline, a timeout, no checkout) is a recorded failed step (rule 18).
     - The step only records. Nothing is fetched or rebuilt.
18. **Each window leaves a record** in the server's state directory: when it ran, each step's result. A failed step is recorded and the window goes on to the next. Tool answers do not show it before parity (Done 1 compares them with the fork); after parity it is shown in status.

## Version control

19. **Tessera reads version control and never writes it.** It makes no commit, no ref move, no checkout and no staging write in a user's repo.
   - **One seam.** Every version-control read in shipped code goes through one trait that names no version-control concept. Git is one implementation of it. Another can be added without touching the code that calls it.
   - **The seam answers four questions:** which revision a folder is at; which paths changed between two revisions (added, changed or deleted); which files are tracked; and where the working copy's root is.
   - **Exempt:** test helpers that build real repos.
   - **The one write** into a repo's version-control folder is installing the fork's sync hook, which a user asks for. It lives on the git implementation only, outside the trait, and changes no history.

## Transport

20. **Sessions reach the one server over MCP streamable HTTP.** The server serves it on 127.0.0.1, on a fixed port recorded in its state folder, local only.
   - **The port** is chosen once and recorded in the state folder (`<state>/http-port`). Whichever needs it first (install writing an entry, or the server starting) picks a free port on 127.0.0.1 and records it. The server binds exactly that port, never another, because every entry's URL names it. If another program holds the port, the server logs it and keeps serving its socket, `ccting daemon` shows it, and sessions use the fallback (rule 22).
   - **Local only.** The server binds 127.0.0.1, never all interfaces. It refuses a request whose `Origin` header names a non-local origin, as the MCP transport spec requires against DNS rebinding.
   - **Sessions** follow streamable HTTP's own rules. The server issues `Mcp-Session-Id` at initialize, and a client's DELETE ends the session. A session the server no longer knows (after a restart) gets 404, and the client initializes again.
21. **A session's MCP entry is `{"type": "http", "url": "http://127.0.0.1:<port>/mcp", "headers": {...}}`.** The launch settings (rules 4 and 5) and the tool list travel as headers, filled from the session's environment.
   - `Codegraph-Launch-Dir: ${PWD}`.
   - `Codegraph-Focus: <dir>,<dir>`, written only by a writer that has a focus (codeteam fills it from the zone, rule 14).
   - `Codegraph-Tools: ${CODEGRAPH_MCP_TOOLS:-}`. The `:-` default is there because Claude Code refuses a config that names an unset variable with no default.
   - Each header carries what `serve --mcp` carries for the same environment, so a session gets the same anchor, focus and tool list over either transport, and the same answers.
   - An HTTP entry cannot start the server. The login service that `ccting install` registers keeps it running (`SPEC-install-2026-11-18.md`, item 9).
22. **`serve --mcp` is the fallback,** for clients without HTTP and for when the server is down. It is one process, never a launcher plus a child. It finds the server or starts it; the server it starts is the detached machine server, not a child of the session.

## botLink

23. **`ccting botlink` is the one-shot command path** for agents that cannot hold an MCP connection, such as cloud sandbox agents.
   - It has four operations: `ping`, `list`, `call` and `rpc`.
   - It runs one process per MCP operation, and writes JSON on stdout only.
   - It writes nothing on stderr, even where rules 42 to 44 give other commands a stderr line. A failure, including a state directory that cannot be named and a server it can neither reach nor start, is `{"ok":false,"error":"<why>"}` on stdout, with exit 1.
   - It is local only: it talks to the one Tessera server on the machine.
   - Given no socket and no URL, it finds or starts the machine server as every command does (rule 39). A socket or URL given to it is only reached, never started.
   - The binary invoked by the name `ccting-botLink` runs `botlink`, as `mootx01-botLink` runs mootx01's. The name is the command's, so it follows `ccting`, and it runs nothing else, so it is not a second name for the command. Install places no such link (`SPEC-install-2026-11-18.md`, item 4). The name is there for a caller that copies or links the binary under it.
   - It behaves as mootx01's botLink does (mootx01-ee `docs/specs/MOOTX01_BOTLINK_SPEC.md`, `apps/mootx01/rust/src/commands/botlink.rs`).

## Tokens saved

24. **Every answer that replaces reading opens with a tokens-saved line.** That is every search, callers, node and explore answer, from the MCP tool and from the CLI command alike. The line is the answer's first:

    `[tessera] tokens saved ≈ N (P%) — this output ≈ X tok vs <baseline> ≈ B tok (estimate)`

   - Tokens are characters divided by 4.
   - The line ends with an ask: at the end of its reply, the agent tells the user the total saved this turn, summed across Tessera's calls.
   - The line, the ask and the `saved` object (rule 26) follow graft 0.16's (`/Volumes/llm_models/archive/replay-bench/cases/gs002/wt/fleet/golden/graft-0.16/grep/`, the `.txt` and `.json` files). The baseline is Tessera's own (rule 25).
25. **The baseline is the reading the answer replaced:** the files the agent would have read to get the answer.
   - They are the files that hold the answer's symbols, taken in the answer's rank order, at most 8 per call.
   - A file is credited once per session.
26. **JSON output carries the same numbers in a `saved` object:** what was counted and its character total, as `"saved": {"files": <count>, "baselineChars": <characters>}`.
27. **An off switch** in Tessera's user configuration (`~/.config/tessera`), documented in its help, turns the line and the ask off. The JSON field stays.
28. **Each answer appends one line to `savings.jsonl`** in Tessera's state folder (`~/.local/state/tessera`; `SPEC-install-2026-11-18.md`, item 2): the time, the folder, the verb, the output tokens, the baseline tokens and the session key, so savings can be totalled per team and day.
   - The session key is the value of the environment variable `CODETEAM_SESSION`.
   - When `CODETEAM_SESSION` is unset, no line is written.
29. **The help text says what the number is:** an estimate of the reading the answer replaced.
30. **Against the fork.** The line is a deliberate difference from the fork. Parity runs set the off switch, and the JSON `saved` field is a known difference.
31. **It is a milestone after Done,** not part of Done.

## Answers for Xiu

The contract is `~/dev_docs/forge-design/charters/xiu/SPEC-ting-xiu.md` (MISSION, Done, item 11). These rules settle what it leaves open for Part A.

32. **The command is `ccting`** (MISSION, "Names"), as the contract names it. Each answer the contract names is an MCP tool and a `ccting` command with `--json`.
33. **A file's `hash` is the SHA-256, lowercase hex, of its bytes on disk** when Tessera read it for this answer.
   - `stale: true` means the index's copy of the file differs from the disk: the hash of the indexed content does not match the disk's.
   - A stale answer gives the disk hash, never the indexed one.
34. **A symbol id is `<repo-relative path>::<qualified name>`, with the qualified name exactly as the index stores it.** For Python that is `pkg/mod.py::Class::method`. Xiu treats an id as opaque: it gets ids from Tessera's answers and passes them back unchanged.
35. **A file the asker names that the index does not hold:**
   - if Tessera indexes that kind of file, the answer is `stale: true` with the disk hash and no symbols;
   - if Tessera does not index it (an ignored path, or a language it does not parse), the answer says so in plain words, with the disk hash and no symbols, and is not `stale`.
36. **`symbol` on a stale file catches the file up first,** as `changed` would (rule 38), and then answers from the new index. If the catch-up does not finish within the call's time bound, the answer is `stale: true` with the disk hash and no `source`: old lines are never returned as current.
37. **`parse-check` reports the grammar's own errors.** `parses: false` when the parse tree holds an error or a missing node, each given as `{line, col, message}`. `line` is 1-based and `col` is 0-based in UTF-16 units, as every position the index stores. A file the index still reads by its fallback walker can answer `parses: false`.
38. **`changed` answers `{accepted: [...], refused: [{path, reason}]}`.** A path outside the asker's working folder, or one Tessera does not index, is refused with its reason in plain words. Every accepted path is re-read before Tessera's next answer about it.

## The command line through the server

MISSION, Done, item 7: `ccting` sends each question to the one server, and no command opens an index itself.

39. **Every `ccting` command asks the one server.** A command that finds no server starts the detached machine server, as `serve --mcp` does (rule 22), so the bare binary works alone (`SPEC-install-2026-11-18.md`, item 6).
   - A command whose output is an MCP tool's answer, exactly as the tool gives it, sends that tool's call. `explore` asks `codegraph_explore`.
   - Every other command is answered by a server request on the CLI's own control connection. That includes a command that prints a tool's answer in its own form, such as `grep`, whose zero-hit note goes to stderr. These requests are not MCP tools and never appear in `tools/list`, so the tool list stays the fork's.
   - The server computes each answer and the command prints it. Each command keeps its output text and its exit codes as they are.
   - Each command answers from the index it picks today: the nearest index at or above its path; `blast` and `orphans` also keep their check for a nested repo. Every request a command sends, tool calls included, carries that choice to the server. The server's own choice for MCP sessions does not apply to it.
40. **Index writes go to the builder through the server** (rule 9). `init`, `index`, `sync` and `checkpoint --fresh` ask the server, which queues the work on the builder and answers when it is done. The builder takes any root it is asked for. No command writes an index itself, not even as a fallback when the builder does not answer.
41. **`serve --mcp` never answers from an index it opens itself.** It reaches or starts the machine server (rule 22). If it cannot, each tool call is answered with an error that says why in plain words. Requests that read no index, such as `initialize`, `ping` and `tools/list`, are still answered, so the session sees its tools and gets the reason when it calls one.
42. **`CODEGRAPH_NO_DAEMON` changes nothing.** A command or `serve --mcp` that finds it set writes one line on stderr saying the variable is ignored, and goes on through the server.
43. **A state directory that cannot be named** (for example a relative `CODEGRAPH_STATE_DIR`) is an error. Without it no command can find the server, so the command names the bad value on stderr and exits 1.
44. **A command that can neither reach nor start the server** says why on stderr and exits 1. There are two exceptions. `prompt-hook` prints nothing and exits 0, so the hook never stands in the way of a prompt. `botlink` gives the reason as JSON on stdout and exits 1 (rule 23).

## Absence: what an answer did not find

MISSION, Done, item 13. These rules add lines and fields to answers; they change no entry, so the entries still match the fork's (MISSION, Done, item 1: output text and JSON fields are not compared).

45. **Every `callers`, `impact`, `orphans` and `affected` answer says whether it is complete.** It is complete only when none of the reasons in rule 46 applies to it. Otherwise it may be missing edges, and it names each reason that applies, with the files, names or counts behind it.
   - In text: after the entries, and before the index lines (rule 53), one line: `Complete.` or `May be missing edges: <reason>; <reason>`. Each reason is its plain words from rule 46 followed by what it applies to (for example `3 unresolved references named parse`).
   - In JSON: `"completeness": {"complete": <bool>, "reasons": [{"kind": "<kind>", "detail": "<plain words>"}]}`.
   - The CLI command and the MCP tool give the same line and the same object.
   - A `--quiet` form, which prints only its entries for a pipe, writes them alone on stdout. Its completeness line, its `Stale:` and `Index:` lines (rule 53) and its uncertain marks (rule 49; one line `Reached only through uncertain edges: <entry>` per marked entry) go to stderr.
46. **The reasons an answer may be missing edges.** The list is closed; a new reason is a change to this rule.
   - `unresolved`: the index holds references that the resolver left unresolved under a name the answer asked about or passed through.
   - `name-only`: an edge in the answer was bound by name only (rule 50), so a same-named symbol elsewhere may own the call.
   - `dynamic`: the answer asked about or passed through a method that dynamic dispatch can reach (a member of an interface, trait or protocol, a method a subclass can override, or any method in a dynamically typed language), and the index binds such a call only where it can see the receiver's type.
   - `not-indexed`: files that could hold a caller are not in the index: files that failed to parse or were read only by the fallback walker, paths the index ignores, files in a language Tessera does not parse, and paths a sparse folder with no base does not hold (rule 3). The detail gives their count.
   - `stale`: a file the answer used differs on disk from the index (rule 53).
   - `cut-short`: a limit or a depth stopped the answer before it was finished. The detail names the limit.
   - `incomplete-index`: the index's last build or sync did not finish (rule 56).
   - `not-run`: the answer read the index but its query did not run, so it holds no entries; for example, the text search it needs cannot open. The detail says why.
47. **An empty answer says what was searched, never what exists.** An answer with no entries says, for example, `No callers found in the index`, then its completeness line. It never says that a symbol has no callers, is unused or is dead. `orphans` calls its entries symbols with no callers found.
48. **`affected` says what it measures.** Its text opens with the line `Tests reached through the code graph, not tests shown to cover the change.`, and its JSON carries `"basis": "graph-reachability"`. A test that reaches the change only by a path the graph cannot follow is not listed, and its completeness line says so where rule 46 gives a reason.

## Uncertainty: edges the index is not sure of

MISSION, Done, item 14.

49. **`explore`, `impact` and `affected` mark each low-confidence or name-only edge where it appears.** `suspects` keeps its own list too.
   - In text, the edge's line carries `[name only]`, `[low confidence <n>]`, or both.
   - In JSON, the edge carries `"confidence": <n>` and `"nameOnly": <bool>`.
   - In `impact` and `affected`, an entry reached only through marked edges is marked `[reached only through uncertain edges]` (JSON `"uncertainPath": true`).
   - `affected`'s JSON entries are plain paths, so its marked entries are listed again in `"uncertainTests": ["<path>"]`, beside `affectedTests`. It is left out when no entry is marked.
50. **Which edges are marked.** Both tests are the ones `suspects` already uses (`crates/tool-support/src/queries_shared/is_candidate_edge.rs`; `crates/tool-suspects/src/suspects/edge_flags.rs`), so the marks and `suspects` never disagree.
   - **Name-only:** a call edge the resolver bound by `fuzzy`; by `exact-match` from another file; or by `instance-method` below the declared-instance confidence.
   - **Low-confidence:** an edge whose confidence is below 0.8, the fork's line for `suspects`. An edge with no confidence recorded counts as 1.
51. **What the confidence number means.** The resolver gives each edge a fixed score for the way it bound that edge. Every resolution method, and each case inside one, has its own value, the same as the fork's.
   - The score puts edges in order, from those bound by an import, a qualified name or a known type, down to those bound by a name alone.
   - It is not a probability, and it is not calibrated: 0.9 does not mean nine in ten such edges are right.
   - `docs/lanes/resolve.md` lists each value with the method and case that give it. Every tool's help that shows the number says, in one line, that it is a ranking of how the edge was bound and not a probability. Both land before or with the first answer that shows the number (rule 49).
   - The one measured statement about it is the correct-answers scorecard (MISSION, Done, item 12): for each band of the score, how many edges in the labelled set were right.

## Freshness: which index an answer came from

MISSION, Done, item 15.

52. **Each index has a state:** the version-control revision it records (rule 11), and its write count. The builder raises the write count by one in the same write as each cold build, sync, catch-up or fold it finishes on that index. A layered answer's state is the states of its layers, top layer first.
   - The count starts at 0. An index that has no count yet, including every index made before this rule, reads `write 0`. It is a count of finished jobs, not a time or a revision stamp.
   - A job that writes no row to a complete index has nothing to finish: the count and the rows stay as they were. Such a job may still record the revision it found, with the digest of the scope files it read (rule 11), in one write that sets no mark (rule 56). That changes the state's revision and leaves the count and the rows as they were. A job run on an index that is not complete finishes it even when it writes no row, and that finish raises the count and clears the mark (rule 56).
53. **Every answer names the state it came from.**
   - In text, the answer ends with `Index: <revision> write <count>`; a layered answer gives one such line per layer, top first.
   - In JSON: `"indexState": [{"folder": "<path>", "revision": "<revision>", "writes": <count>}]`, top layer first.
   - A layer that records no revision, or an empty one, gives `no revision` in its text line (`Index: no revision write <count>`) and `"revision": null` in JSON.
   - The answer lists each file it used that is stale: its content on disk differs from the index's copy (rule 33's hash test). Every stale file is listed, none cut by a limit, by its path relative to the project root, as the answer's entries name files.
     - In text, one line `Stale: <path>` per file, after the completeness line (rule 45) and before the `Index:` lines.
     - In JSON: `"staleFiles": ["<path>"]`, after `indexState`. It is left out when no file the answer used is stale.
   - A text answer printed by the CLI whose zero-hit note goes to stderr (`grep`) writes its `Stale:` and `Index:` lines to stderr too, after the note, so stdout stays empty when nothing matched.
   - An answer that gives guidance in place of entries after it has read the index (the index is not caught up, or its query did not run) names its state like any other answer. In JSON it is one object, `{"message": "<the guidance>", "completeness": {...}, "indexState": [...], "staleFiles": [...]}`, with `completeness` only for the answers rule 45 names and `staleFiles` only when a file it used is stale. A refusal given before any index is read (arguments that do not parse, a base ref the checkout does not have) reads no state and names none.
54. **One answer reads one state.** Every row an answer uses from one index comes from the same state. A write the builder finishes while the answer is being read is not seen by that answer; the next answer sees it.
55. **Source and relationships come from the same state.** An answer that shows a file's source (`explore`, `node` with code, `symbol`) shows it as that state indexed it.
   - When the disk differs from the index for that file, the file is caught up first and then answered, as rule 36 does.
   - If the catch-up does not finish within the call's time bound, the answer leaves the file's source out and lists the file as stale. Lines read from disk are never shown beside relationships from an older state.
   - A folder whose revision has moved since the index recorded it (a branch switch or a checkout) is caught up first in the same way, and an answer that cannot wait names both revisions and lists the files that differ as stale.
   - An index copied in from a sibling (rules 11 and 12) keeps the sibling's state until its catch-up finishes. Until then its answers name that state, never the folder's own revision.
56. **A build or sync cut short is never shown as finished.** A cold build, sync, catch-up or fold that stops before it finishes (killed, crashed, or the machine lost power) leaves the index at its last finished state, or marks the index incomplete.
   - A job that can be cut short partway sets the incomplete mark in its first write. It clears the mark in the same write that raises the write count (rule 52), so a job that stops leaves the mark set.
   - A write may come before the mark only if a job stopped right after it would still leave the index at its last finished state, with nothing the next job needs to see lost. A row written or removed never qualifies, nor does a change to the recorded revision or scope digest (rule 11) in a job that writes or removes rows.
   - A job that writes no row to a complete index (rule 52) records the revision and scope digest it found in one write, which sets no mark and leaves the count as it was. The job has found that the rows already match that revision and scope. Stopped before the write, it leaves the last finished state; stopped after it, it leaves the same rows under the revision and scope they match.
   - An index made before this rule, or one no job has finished, has neither a count nor a mark, so nothing shows whether its last job finished. It is not read as complete: the first time it is opened, one sync is queued on it, and until that sync finishes its answers give `incomplete-index`.
   - An answer from an incomplete index names its state and gives `incomplete-index` (rule 46).
   - The next build or sync on that index finishes the work or starts it again.
   - MISSION, Done, item 15 names the tests: an edit made while a query runs, a branch switch, a sibling copy, and a build or sync killed partway.

