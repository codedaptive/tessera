//! File watching, watch policy and project scan configuration.

mod policy;
pub mod project_index;
mod watcher;
pub use policy::*;
pub use project_index::*;
pub use watcher::*;
