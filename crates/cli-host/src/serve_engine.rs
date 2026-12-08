//! The engine `serve` serves from.

use ::server_host::builder::ProjectBuilder;
use ::server_host::engine::Engine;
use ::server_host::pinned_open::root_is_pinned;
use ::server_core::projects::OpenProjects;
use ::server_core::projects::ProjectOpener;
use ::server_core::protocol::ToolRegistry;
use ::tool_support::project::{open_indexed_project, open_indexed_project_in};
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

/// An engine serving `registry` whose table opens each project from its index (the tools lane's
/// `open_indexed_project` for the server's own data folder, `open_indexed_project_in` for another folder a request
/// names) and closes one unused for `idle`. The table's pin check is `root_is_pinned` on the
/// registry of `state_dir`, so the idle close keeps a pinned root: the fork's `trimProjects` skips a pinned root
/// with no mode gate (4fdda779 `src/mcp/tools.ts:3059`, `if (!this.closing && pinned(root)) continue;`). With
/// `builder`, the call gate asks it to `ensure` when disk, open-handle, hold, seed or rebuild checks require it,
/// and every root whose row in the server's own folder the table lets go of is released from it (a row in another
/// folder releases nothing: the builder's release has no folder form, and the root's own hold is not that row's);
/// stopping it stays with the caller, once the engine has shut down. None (no `builder_program` in the
/// environment, as in `ServeEnv::from_process` and tests): no builder, and the engine answers from whatever
/// indexes exist.
pub(super) fn serve_engine(
    registry: impl Into<Arc<ToolRegistry>>,
    idle: Option<Duration>,
    builder: Option<Arc<dyn ProjectBuilder>>,
    state_dir: &Path,
) -> Engine {
    let opener: ProjectOpener = Arc::new(open_indexed_project);
    let projects = OpenProjects::new(opener, idle).with_opener_in(Arc::new(|root: &Path, name: &str| {
        open_indexed_project_in(root, Some(name))
    }));
    let state = state_dir.to_path_buf();
    projects.set_pin_check(Arc::new(move |root: &Path| root_is_pinned(&state, root)));
    let Some(builder) = builder else {
        return Engine::new(registry, projects);
    };
    let releaser = builder.clone();
    let projects = projects.with_release_hook_in(Arc::new(move |root: &Path, folder: Option<&str>| {
        if folder.is_none() {
            releaser.release(root);
        }
    }));
    Engine::new(registry, projects).with_builder(builder)
}
