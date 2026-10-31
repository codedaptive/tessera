//! The tools a session serves.

use super::Tool;

/// The tools a session lists and calls, in registration order, one per name. The tools lane fills it; the
/// server only reads it (`get`, `definitions`, `listed_definitions`).
pub struct ToolRegistry {
    pub(super) tools: Vec<Box<dyn Tool>>,
}
