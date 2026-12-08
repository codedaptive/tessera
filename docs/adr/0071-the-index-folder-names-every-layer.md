# 0071. The index folder a command names applies to every layer of its answer

- Date of the decision: 2026-12-08
- Decided by: the designer, from server spec rules 11 and 39 and the fork's `CODEGRAPH_DIR`, while Bob was away. Asked
  by tools (#21760), while building the request's folder into tool-support's opens.

## What changed in the spec

- `SPEC-codegraph-server-2026-10-30.md`, rule 39, a new sub-bullet under the index choice. In a layered answer, the
  folder name the request carries applies to every layer's root, bases included. A base with no index in that folder
  has no index for that answer, and its index under another name is never read in its place.

## Why

- The fork reads its one folder name for every root it touches. Its worktree seed copies from the source sibling's
  folder into the target's under that same name (4fdda779 `src/extensions/host/worktree-lifecycle/seed.ts:658-663`).
  A shell that sets `CODEGRAPH_DIR` therefore sees one family of indexes, all under that name.
- The name exists so that two environments sharing a working tree never share an index (4fdda779
  `src/directory.ts:33-40`: Windows and WSL). Reading a base under the default name beneath a layer under the
  command's name would bring back exactly that sharing, inside one answer.
- A layer records the revision and scope of the base it was built over (rule 11). A layer under one name over a base
  under another would pair indexes that no build ever paired.

## Consequences

- Tool-support's layered opens carry the request's folder to each layer's root, as its plain open does.
- MCP sessions still use the server's own folder for every layer (rule 39).
