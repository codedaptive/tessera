//! The fork's `explore`, `context` and `affected` commands: `explore` asks the machine server; the others run
//! the tools lane's public APIs.

mod affected;
mod context;
mod explore;
pub use affected::*;
pub use context::*;
pub use explore::*;
