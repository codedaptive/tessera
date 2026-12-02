//! `vb_project_of`: the VB.NET project a file belongs to.

use ::resolve_base::context::ResolutionContext;

use super::vb_project_file;

/// The directory of the nearest directory holding a `.vbproj`, at or above `file`'s own directory, project-relative
/// with `""` for the root (fork `projectOf` and `projectOfDir`, vbnet-receivers.ts:609-635); `None` with no project
/// root, or when no directory up to the root holds one.
pub(crate) fn vb_project_of(file: &str, ctx: &dyn ResolutionContext) -> Option<String> {
    let mut dir = file.rfind('/').map_or("", |cut| &file[..cut]);
    loop {
        if vb_project_file(dir, ctx).is_some() {
            return Some(dir.to_string());
        }
        if dir.is_empty() {
            return None;
        }
        dir = dir.rfind('/').map_or("", |cut| &dir[..cut]);
    }
}
