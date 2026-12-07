# 0060. A linked worktree has two `info/exclude` scope files

- Date of the decision: 2026-12-07
- Decided by: the designer, from MISSION (the fork's code decides behaviour) and server spec rule 11, while Bob was
  away. Asked by extract (#20414) after sync and Kong found the question (#20407) and Orc-Tessera ordered, then
  withdrew, a switch to the common file (#20409, #20415).

## What changed in the spec

- `SPEC-codegraph-server-2026-10-30.md`, rule 11, **Scope files**: "the repository's `info/exclude`" became "its
  `info/exclude` files", named. A plain repository has one. A linked worktree has two, and both are scope files:
  - the one in the folder's own git directory (`<common>/worktrees/<name>/info/exclude`), which is read as the fork
    reads it and applies to every listed file, tracked ones included;
  - the common git directory's, which git applies when it lists the untracked files.

## Why

- "The repository's `info/exclude`" read two ways in a linked worktree, and three readers took it differently: Kong on
  2026-11-12 (r24-vcs-shared#1), sync and Kong on 12-07 (#20407), and Orc-Tessera's order of 12-07 13:10.
- The fork reads both files, in different places (4fdda779 `src/extraction/index.ts`).
  - `buildDefaultIgnore` (`:642-656`) merges `readGitExcludeExtraPatterns` (`:567-571`), which reads `info/exclude`
    under `resolveGitDir` (`:499-515`). For a linked worktree that is the worktree's own git directory, because
    `resolveGitDir` follows the `.git` file's pointer. The matcher applies to tracked files too (`:637-639`).
  - The untracked files come from `git ls-files -o --exclude-standard` (`:1421`), and git reads the common
    directory's `info/exclude` for that.
- Reading the common file in place of the worktree's own, as git alone does, would drop tracked files that the fork
  keeps in a linked worktree. Done item 2 compares worktree copies, so that would be a failure.
- The fork's catch-up after open walks the tree again under the scope it reads afresh (ADR 0051). It therefore sees an
  edit to either file. Rule 11 already asks Tessera's catch-up to see what the fork's sees; the spec now names both
  files, so that the scope digest covers both.

## Consequences

- Extract keeps `read_git_exclude_extra_patterns` on the worktree's own file. The order extract-common-exclude stays
  withdrawn.
- In a linked worktree, sync's scope digest (`Vcs::ignore_rule_files`) names both files: the worktree's own, which
  the scan reads, and the common one, which git's untracked listing reads. In a plain repository they are the same
  file.
- The fork's comment (`:565`, `:636`) says its intent was to match `git ls-files --exclude-standard`. Reading the
  worktree's own file and not the common one falls short of that in a linked worktree. Tessera matches the fork until
  the reference moves (MISSION, "What it must match", item 1).
