//! Source-file discovery, content, language detection, limits and project configuration, and per-language helpers
//! (`cpp`, `js`, `liquid`, `pascal`).

pub mod content;
pub mod cpp;
mod discover;
pub mod js;
mod language;
mod limits;
pub mod liquid;
pub mod pascal;
mod project_config;
pub use content::*;
pub use discover::*;
pub use language::*;
pub use limits::*;
pub use project_config::*;
