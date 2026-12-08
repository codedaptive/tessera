# 0068. An answer that cannot wait for a moved folder gives the folder's revision as `Folder:` and `folderRevision`

- Date of the decision: 2026-12-08
- Decided by: the designer, from server spec rules 53 and 55, while Bob was away. Asked by Orc-Tessera (#21567), from
  tools' Done 15 verdict work (#21558, `tools-verdict8`, finding at `explore_parts.rs`:97). Tools' pick and Orc's,
  taken with three additions: where the line goes under `--quiet`, the folder with no revision, and the copied-in index.

## What changed in the spec

- `SPEC-codegraph-server-2026-10-30.md`, rule 55, the bullet on a folder whose revision has moved: two sub-bullets
  give the form for "names both revisions".
  - The index's revision stays in its `Index:` lines and `indexState` (rule 53).
  - The folder's own revision is given only on an answer that could not wait for that catch-up:
    - in text, one line `Folder: <revision>` after the `Stale:` lines and right before the `Index:` lines, written
      wherever those lines go;
    - in JSON, `"folderRevision": "<revision>"` right after `indexState`.
  - A folder with no revision gives `Folder: no revision` and `null`, as rule 53 writes one.
  - It names the folder the answer was asked for, once, in a layered answer too.
  - An index copied in from a sibling gives none.

## Why

- Rule 55 asked an answer to name both revisions, but rule 53 gives a form only for the index's state. The second
  revision, the folder's, had no line and no key, so each tool would have chosen its own.
- A line of its own, beside the `Stale:` and `Index:` lines, keeps the index's state as rule 53 writes it. Folding the
  folder's revision into `indexState` would mix the disk's revision into the index's state, which rule 53 keeps to what
  the index recorded.
- It goes where the `Index:` lines go (stderr under rule 45's `--quiet` and in rule 53's `grep` case), so a pipe's
  stdout keeps only the entries, as it does for the other state lines.
- The next bullet of rule 55 says a copied-in index's answers name the sibling's state, never the folder's own
  revision, until its catch-up finishes. The new line would break that, so it is not given there.

## Consequences

- Tools: the shared one-state endings write the line and the key when an answer is given before a moved folder's
  catch-up finishes, and the CLI and MCP forms match (rule 45).
- Answers from a folder whose revision has not moved, and every copied-in index, are unchanged.

## Addendum (tools #21582, same day)

- **A folder whose revision cannot be read has none.** Its revision is unreadable or empty: an unborn branch, or a
  folder no longer in a repository. It has moved when the index records a revision, and has not moved when the index
  records none either. Rule 55 now says so.
- Why: rule 53 treats "no revision" as a value with its own form, and this rule's `Folder: no revision` exists only
  for this case. Tools' first cut (`revision_moved.rs`:13-16) read an unreadable HEAD as not moved, so the line was
  never reached. An unborn branch made by `switch --orphan` empties the tree, which is as much a checkout as any.
- It converges. With version control silent, the catch-up's start owes a clear of the stored commit, and its finish
  writes it empty (`GitIndexSnapshot.clear`, `crates/index/src/git_state/git_index_snapshot.rs`:14-18). The next call
  then finds no revision on both sides.
