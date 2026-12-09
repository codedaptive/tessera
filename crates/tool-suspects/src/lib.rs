//! Building blocks of the `codegraph_suspects` tool: call edges the resolver bound by name
//! only, ranked by the confidence the resolver gave for how it bound each, not a probability (fork
//! `src/extensions/resolution/suspects.ts` and `extension.ts`).
//! `suspects` reads candidate rows from the store, ranks and prints them; `handlers` holds the tool's arguments, its
//! definition, its handler and the `SuspectsTool` that serves it.

pub mod handlers;
pub mod suspects;
