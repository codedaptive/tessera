//! A call-local snapshot of the project's configured ranking paths.

use std::borrow::Cow;
use std::path::{Component, Path, PathBuf, MAIN_SEPARATOR};
use std::sync::Arc;

use super::IndexedProject;
use crate::extract::load_deprioritize_patterns;
use crate::shared::GitignoreRules;

impl IndexedProject {
    /// Read the owner's current patterns once; subsequent calls pick up its config reloads.
    pub(crate) fn deprioritized_paths(&self) -> Option<Arc<dyn Fn(&str) -> bool + Send + Sync>> {
        let patterns = load_deprioritize_patterns(&self.root);
        if patterns.is_empty() {
            return None;
        }
        let rules = GitignoreRules::from_lines(&patterns);
        let root = self.root.clone();
        Some(Arc::new(move |file_path| {
            let mut normalized = PathBuf::new();
            let relative = if Path::new(file_path).is_absolute() {
                // Node paths need not exist: path.relative in the fork is lexical, not symlink-aware.
                for component in Path::new(file_path).components() {
                    if component == Component::ParentDir {
                        normalized.pop();
                    } else {
                        normalized.push(component.as_os_str());
                    }
                }
                let Ok(relative) = normalized.strip_prefix(&root) else {
                    return false;
                };
                relative.to_string_lossy()
            } else {
                Cow::Borrowed(file_path)
            };
            if relative.is_empty()
                || Path::new(relative.as_ref()) == Path::new(".")
                || relative == ".."
                || relative.starts_with("../")
                || relative.starts_with("..\\")
            {
                return false;
            }
            rules.ignores(&relative.replace(MAIN_SEPARATOR, "/"))
        }))
    }
}
