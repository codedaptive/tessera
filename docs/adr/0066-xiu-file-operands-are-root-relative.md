# 0066. A Xiu file operand is relative to the index root, never to the working directory

- Date of the decision: 2026-12-07
- Decided by: the designer, from the Xiu contract (`SPEC-ting-xiu.md`; `SPEC-xiu-surface.md`) and server spec rules
  34 and 38, while Bob was away. Asked by Orc-Tessera (#20936) from the review of server-xiu-cli-a
  (`workcrews/server/ledger/reports/ff-xiu-cli-a.md`:17). Orc's pick, resolving against the working directory, was
  not taken. The code as built stays.

## What changed in the spec

- `SPEC-codegraph-server-2026-10-30.md`, rule 32 gains a bullet, **A file operand**.
  - A path given to `symbols-in`, `parse-check`, `changed`, `module-path` or `imports` is relative to the index root,
    or absolute.
  - A relative path reads the same from the command line and over MCP, whatever the working directory.
  - Rule 38's "the asker's working folder" is its working copy, not its working directory.

## Why

- Xiu's paths are relative to the repository root everywhere. Ids are `<repo-relative path>::<name>`, answers name
  files that way, and Xiu's own JSON lists `"path": "crates/a/src/x.rs"`. After every write, Xiu sends Ting the
  changed paths (A4).
  - Read against the working directory, a path Xiu takes from an answer and sends back would miss whenever Xiu runs
    below the root: `crates/a/src/x.rs` from `crates/a` would become `crates/a/crates/a/src/x.rs`.
  - `changed` would then refuse it or re-read the wrong file, and the next answer would be stale.
- The fork's own `affected` reads its file arguments relative to the index root (`normalize_index_path`), so the
  binary has one reading.
- A shell user who wants a path relative to the working directory can give it as an absolute path (`$PWD/a.ts`).

## Consequences

- No code changes: the CLI forms already send the operand as typed, and the tools read it from the index root.
- Run from `src/`, `ccting changed a.ts` names `<root>/a.ts`. If that file is not indexed, rule 38 refuses it in
  plain words.
- For Bob's review: a shell user may expect the opposite reading.
