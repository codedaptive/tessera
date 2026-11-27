# CodeGraph server spec

Decided by Bob, 2026-10-30. Contains only those decisions. R-24 (Bob, 2026-11-11) amended rules 3, 7 and 11 and added rule 19. R-35 (Bob, 2026-11-23) added rules 20-22: sessions reach the server over HTTP, and the launch settings below travel either way.

## Server

1. **One server per computer.** It serves any repo or directory on the machine.
2. **Databases on demand.** A database is opened when a call needs it and closed after **10 minutes** idle. There is no limit on how many are open at once.
3. **An index covers the paths its folder holds** (R-24). For a full working copy, that is the whole repo. For a sparse one, it is only the paths checked out.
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
   - **Either way, a call on a registered folder is answered over its base** (R-24). The folder's own rows answer where it has them, its base's rows answer the rest, and the two are merged into one answer that covers the whole repo (rule 11).
8. **No security or access control** beyond the repo anchor.

## Index building

9. **One long-lived builder process with a queue**, separate from the server. It does every index write: cold builds, catch-ups after a copy, and syncs.
10. **Small syncs go ahead of cold builds** in the queue.

## Worktree indexes

11. **A folder gets its index by copy-in, or by registration over a base** (R-24).
   - **With no registered base, the first call on a worktree with no index copies one in** from a sibling worktree of the same repo, and adds it to the worktree registry. This is the worktree lifecycle already on `ours`, including cleanup when the worktree is gone and pins. Done 2 compares it with the fork.
   - **Registration.** A caller can register a folder over a *base*: another working copy of the same repo. The base's index answers for what the folder's own layer doesn't hold. A base can have a base of its own, so the folders form a stack. Registration is always explicit and never inferred from version control. codeteam registers each zone over integration (which has a full index) and each request over its zone.
   - **A registered folder has its own index or an overlay, chosen when it is registered.** Neither is a copy of another index.
     - An index holds every path the folder holds (rule 3).
     - An overlay holds only the paths that differ from the base: those that version control reports as changed since the base's revision, plus uncommitted changes.
   - **The overlay is built by the existing sync.** The sync reads through the base and writes only to the overlay.
   - **Merged answers.** Where a folder's own layer holds a path, including a deleted path, its rows win and the base's rows for that path are hidden. This applies all the way down the stack.
     - An edge in a base that points into a hidden row is resolved again, by name, against the merged view. It either finds where its target now is or is reported as unresolved.
     - A merged answer equals the answer from one index synced with the same changes.
   - **No mixed revisions.** A layer records the content revision of the base it was built over. When the base has moved, the layer is brought up to date before it answers.
   - **A landing folds into the base.** When a folder's changes land in its base, the base's index is synced over the paths changed between its revision and the landed one. The same write records the landed revision. Nothing is rebuilt from scratch. A zone lands in integration the same way.
   - **Cleanup.** When a registered folder is gone, its layer and its registration are removed, as copied indexes are.
12. **The copy comes from the indexed sibling with the nearest commit.**
13. **Standing worktrees are pinned**, so they're always open and current as the source for copies.

## Generic

14. **Nothing in CodeGraph is codeteam-specific.** codeteam supplies `--focus` from `CODETEAM_ZONE` and deploys the hook.

## Maintenance (Bob, 2026-11-04, R-15)

15. **The server runs a daily maintenance window.** It falls due once 24 hours have passed since the last one finished, and runs at the first moment after that when no client has made a call for 30 minutes; it also falls due at server start when the last one is more than 24 hours old. No wall-clock schedule: a machine asleep at night catches up when it wakes. If no 30-minute quiet spell comes within 48 hours of the last window, it runs anyway, still at the lowest priority (item 16).
16. **Maintenance work goes through the builder, at the lowest priority:** behind cold builds, catch-ups and syncs (item 10). A client call that needs the builder never waits on maintenance.
17. **The work, in order:**
   - the builder queue's done-row cleanup (R-14; a no-op until QueueKit's drain call is published);
   - a WAL TRUNCATE checkpoint on each registered index (PersistenceKit `perform_maintenance`, stopped before VACUUM, as the WAL heal does);
   - removing the indexes of worktrees that are gone (the item 11 cleanup, done ahead of need);
   - bringing pinned standing worktrees current (item 13);
   - noting when a newer Moot Kit release is published, so the `docs/MOOT-KIT-ISSUES.md` entries get rechecked (R-6).
18. **Each window leaves a record** in the server's state directory: when it ran, each step's result. A failed step is recorded and the window goes on to the next. Tool answers do not show it before parity (Done 1 compares them with the fork); after parity it is shown in status.

## Version control (Bob, 2026-11-11, R-24)

19. **Tessera reads version control and never writes it.** It makes no commit, no ref move, no checkout and no staging write in a user's repo.
   - **One seam.** Every version-control read in shipped code goes through one trait that names no version-control concept. Git is one implementation of it. Another can be added without touching the code that calls it.
   - **Exempt:** test helpers that build real repos.
   - **The one write** into a repo's version-control folder is installing the fork's sync hook, which a user asks for. It lives on the git implementation only, outside the trait, and changes no history.

## Transport (Bob, 2026-11-23, R-35)

20. **Sessions reach the one server over MCP streamable HTTP.** The server serves it on 127.0.0.1, on a fixed port recorded in its state folder, local only.
21. **A session's MCP entry is `{"type": "http", "url": "http://127.0.0.1:<port>/mcp", "headers": {...}}`.** The launch settings (rules 4 and 5) and the tool list travel as headers, filled from the session's environment.
22. **`serve --mcp` is the fallback,** for clients without HTTP and for when the server is down. It is one process, never a launcher plus a child.
