//! The fork's guidance for a directory refused by automatic indexing or whose build failed.

use crate::shared::PROGRAM_NAME;
use std::path::Path;

/// An empty unsafe reason is a failed build, matching the fork's truthiness check.
pub(super) fn unbuilt_directory_note(project_path: &Path, root: &Path, unsafe_reason: Option<&str>) -> String {
    let why = match unsafe_reason.filter(|reason| !reason.is_empty()) {
        Some(reason) => format!(
            "codegraph does not build an index for {} ({reason}), which is too broad or too sensitive to index",
            root.display()
        ),
        None => format!(
            "the build of the index for {} failed, and codegraph will not retry it until the CodeGraph server restarts",
            root.display()
        ),
    };
    format!(
        "The directory at {} isn't indexed with codegraph, and {why}. \
         Use your built-in tools (Read/Grep/Glob) for code in it. \
         A project inside {} is indexed when you name it: pass a projectPath that is a git repository \
         inside it, or a directory the user has set up with '{PROGRAM_NAME} init'.",
        project_path.display(),
        root.display()
    )
}
