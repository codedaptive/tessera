# 0051. A catch-up sees a scope-file change that version control does not report

- Date of the decision: 2026-12-03
- Decided by: the designer, from MISSION (the fork decides behaviour) and server spec rules 11 and 52, while Bob was away

## What changed in the spec

- `SPEC-codegraph-server-2026-10-30.md`, rule 11: a new bullet, **Scope files**. The files that set which paths an index holds are `codegraph.json`, the `.gitignore` files, the repository's `info/exclude` and git's `core.excludesFile`. A change to any of them made while nothing watched is seen by the folder's next catch-up or sync, even when version control does not report it. A path brought into scope is indexed; a path put out of scope leaves the index.
- Rule 52, the bullet on a job that writes no row: "the index stays at its last finished state" became "the count and the rows stay as they were", and recording the revision "changes the state's revision and nothing else".

## Why

- **Scope files.** The sync lane found (sync #19803, Kong's uquzztww#3) that a worktree catch-up folds only the paths git reports. Git never reports `.git/` contents, so an `info/exclude` edit made while no watcher ran was not folded. Rule 11 spoke only of committed and uncommitted changes. Orc-Tessera and the sync lane proposed writing the gap into the spec. The fork does not have the gap. Its catch-up after open is a full reconcile that walks the tree under the scope it reads afresh, `info/exclude` and `core.excludesFile` included (fork 4fdda779, `src/extraction/index.ts:560-575` and `:3836-3844`; `src/index.ts:1314-1316`). Since the fork's code decides behaviour, a catch-up after such an edit has to give the fork's answer. The spec states that and leaves the mechanism to the sync lane. A stored digest of the scope files compared at catch-up, with a whole-tree reconcile when it differs, is one way to do it.
- **Rule 52 wording.** Kong's ylwmwslw#2 (sev 3, via Orc-Tessera #19805): after ADR 0050 the bullet said both that the index stays at its last finished state and that recording the revision changes the state's revision. A state is a revision and a count (rule 52), so the two could not both hold. The bullet now names what stays, the count and the rows.

## Consequences

- The sync lane's catch-up must see a scope-file change that git does not report. A boundary note that states the gap does not meet rule 11. It is a fix-forward for uquzztww#3, routed by Orc-Tessera.
- No code changes for the rule 52 wording.
