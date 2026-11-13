//! Building blocks of the `codegraph_suspects` tool: call edges the resolver bound by name
//! only, ranked by how likely each is wrong (fork `src/extensions/resolution/suspects.ts` and `extension.ts`).
//! `suspects` ranks and prints candidate rows; `handlers` reads the tool's arguments.

pub mod handlers;
pub mod suspects;
