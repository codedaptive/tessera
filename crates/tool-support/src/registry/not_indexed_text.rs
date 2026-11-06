//! `not_indexed_text`: the answer for a path with no index.

use std::path::Path;

use crate::shared::PROGRAM_NAME;

/// The fork's answer when no index is found walking up from `project_path` (its `NotIndexedError` text for a
/// handler with no builder), with `PROGRAM_NAME` for the command. Answered as text, not as an error: an error
/// would teach the agent to abandon the tools for projects that are indexed.
pub fn not_indexed_text(project_path: &Path) -> String {
    format!(
        "The project at {} isn't indexed with codegraph (no .codegraph/ directory found walking up from it), so \
         codegraph cannot query it. Use your built-in tools (Read/Grep/Glob) for that codebase instead. The user can \
         run '{PROGRAM_NAME} init' in that project to index it.",
        project_path.display()
    )
}
