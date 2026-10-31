# CodeGraph server spec

Decided by Bob, 2026-10-30. Contains only those decisions.

## Server

1. **One server per computer.** It serves any repo or directory on the machine.
2. **Databases on demand.** A database is opened when a call needs it and closed after **10 minutes** idle. There is no limit on how many are open at once.
3. **An index always covers the whole repo** of its worktree.

## Launch settings (`serve --mcp …`)

4. **Repo anchor.** The session's launch directory fixes its repo. A call whose path is outside that repo is rejected.
5. **Focus.** `--focus <dir>` (repeatable) applies to the session and all its subagents.
   - Finding tools (search, explore, grep) default to the focus directories, and the caller can ask for the whole repo.
   - Impact tools (callers, impact, blast) always cover the whole repo, and list results outside the focus separately.

## Calls

6. **Every call needs a root path** (`projectPath`). A call without one gets: "missing argument: root path to the code you wish to query".
7. **Worktree hook** (optional, shipped with CodeGraph). A Claude Code `PreToolUse` hook on `mcp__codegraph__.*` sets `projectPath` to the git root of the calling agent's `cwd`.
   - **When deployed, it always wins.**
   - **When not deployed,** callers pass the path themselves.
8. **No security or access control** beyond the repo anchor.

## Index building

9. **One long-lived builder process with a queue**, separate from the server. It does every index write: cold builds, catch-ups after a copy, and syncs.
10. **Small syncs go ahead of cold builds** in the queue.

## Worktree indexes

11. **The first call on a worktree with no index copies one in** from a sibling worktree of the same repo and registers it. This is the worktree lifecycle already on `ours`, including cleanup when the worktree is gone and pins.
12. **The copy comes from the indexed sibling with the nearest commit.**
13. **Standing worktrees are pinned**, so they're always open and current as the source for copies.

## Generic

14. **Nothing in CodeGraph is codeteam-specific.** codeteam supplies `--focus` from `CODETEAM_ZONE` and deploys the hook.
