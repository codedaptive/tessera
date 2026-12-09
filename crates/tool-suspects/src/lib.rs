//! Building blocks of the `codegraph_suspects` tool: call edges the resolver bound by name only, ranked by
//! their flags' weights; low confidence is one of those flags, and the confidence behind it ranks how the resolver
//! bound an edge and is not a probability (fork `src/extensions/resolution/suspects.ts` and `extension.ts`).
//! `suspects` reads candidate rows from the store, ranks and prints them; `handlers` holds the tool's arguments, its
//! definition, its handler and the `SuspectsTool` that serves it.

pub mod handlers;
pub mod suspects;
