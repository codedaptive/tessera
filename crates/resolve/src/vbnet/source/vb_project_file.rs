//! `vb_project_file`: the `.vbproj` file listed in one project directory.

use ::resolve_base::context::ResolutionContext;

/// The name of a `.vbproj` file (the suffix matched case aside) directly in `dir` (project-relative, `""` for the
/// root), the first by name; `None` with no project root, no such file, or a directory that cannot be listed. The
/// directory is listed on disk under `ctx.project_root()`, as the fork lists it (`fs.readdirSync`,
/// vbnet-receivers.ts:617, :663): the graph holds no project files.
pub(crate) fn vb_project_file(dir: &str, ctx: &dyn ResolutionContext) -> Option<String> {
    let listing = std::fs::read_dir(ctx.project_root()?.join(dir)).ok()?;
    listing
        .filter_map(|entry| entry.ok()?.file_name().into_string().ok())
        .filter(|name| name.to_ascii_lowercase().ends_with(".vbproj"))
        .min()
}
