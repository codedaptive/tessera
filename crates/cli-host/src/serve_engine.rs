//! The engine `serve` serves from.

use ::server_host::builder::ProjectBuilder;
use ::server_host::engine::Engine;
use ::server_host::pinned_open::root_is_pinned;
use ::server_core::projects::OpenProjects;
use ::server_core::projects::ProjectOpener;
use ::server_core::protocol::ToolRegistry;
use ::tool_support::project::open_indexed_project;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

/// An engine serving `registry` whose table opens each project from its index (the tools lane's
/// `open_indexed_project`) and closes one unused for `idle`. With `state_dir`, the table's pin check is
/// `root_is_pinned` on the registry there, so the idle close keeps a pinned root, in every engine: the fork's
/// `trimProjects` skips a pinned root with no mode gate (4fdda779 `src/mcp/tools.ts:3059`,
/// `if (!this.closing && pinned(root)) continue;`). None: no pin check, so no root counts as pinned. With
/// `builder`, the call gate asks it to `ensure` when disk, open-handle, hold, seed or rebuild checks require it.
/// Every root the table lets go of is released from it; stopping it stays with the caller, once the engine has
/// shut down.
pub(super) fn serve_engine(
    registry: impl Into<Arc<ToolRegistry>>,
    idle: Option<Duration>,
    builder: Option<Arc<dyn ProjectBuilder>>,
    state_dir: Option<&Path>,
) -> Engine {
    let opener: ProjectOpener = Arc::new(open_indexed_project);
    let projects = OpenProjects::new(opener, idle);
    if let Some(state_dir) = state_dir {
        let state = state_dir.to_path_buf();
        projects.set_pin_check(Arc::new(move |root: &Path| root_is_pinned(&state, root)));
    }
    let Some(builder) = builder else {
        return Engine::new(registry, projects);
    };
    let releaser = builder.clone();
    let projects = projects.with_release_hook(Arc::new(move |root: &Path| releaser.release(root)));
    Engine::new(registry, projects).with_builder(builder)
}
