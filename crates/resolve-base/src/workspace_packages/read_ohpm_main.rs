//! `read_ohpm_main`: an ohpm member's declared entry file.

use crate::context::ResolutionContext;
use crate::jsonc::read_jsonc_file;
use crate::jsonc::OrderedJson;
use crate::paths::escapes_root;
use crate::paths::join_path;

/// `<dir>/oh-package.json5`'s `main` as a project-relative path; `None` when the manifest or the field is missing,
/// blank, or the path leaves the project.
pub(super) fn read_ohpm_main(ctx: &dyn ResolutionContext, dir: &str) -> Option<String> {
    let manifest = read_jsonc_file(ctx, &join_path(dir, "oh-package.json5"))?;
    let main = manifest.get("main").and_then(OrderedJson::as_str)?.trim();
    if main.is_empty() || main.starts_with('/') {
        return None;
    }
    let entry = join_path(dir, main);
    (!escapes_root(&entry)).then_some(entry)
}
