//! The fork's `explore`, `context` and `affected` commands, all answered by the machine server: `explore` sends
//! the `codegraph_explore` tool call; `context` and `affected` send `codegraph/cliCommand`, which the server answers
//! with the tools lane's public APIs (`ContextCliCommand`, `AffectedCliCommand`).

mod affected;
mod context;
mod explore;
pub use affected::*;
pub use context::*;
pub use explore::*;
