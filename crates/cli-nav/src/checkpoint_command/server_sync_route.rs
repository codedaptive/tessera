//! `server_sync_route`: the real route of a `--fresh` sync to the machine server (fork 4fdda779
//! extensions/host/builder/cli-route.ts, `openRoutedSync`).

use ::cli_support::{effective_home, ServeEnv};
use ::server_host::control::{request_project_sync, SyncRouteOutcome};
use ::server_host::daemon::{state_dir, ServerPaths};
use std::path::Path;
use std::time::Duration;

/// How long each server socket has to send its hello: the fork's `HELLO_TIMEOUT_MS`.
const HELLO_TIMEOUT: Duration = Duration::from_secs(5);

/// Asks the machine server of this process's state dir to sync `root`. Reads only `CODEGRAPH_STATE_DIR`,
/// `XDG_STATE_HOME` and `HOME` (a non-empty one, else the OS lookup), as cli-index's `with_released_index_writer`
/// finds the server.
pub(crate) fn server_sync_route(root: &Path) -> SyncRouteOutcome {
    let env = ServeEnv {
        state_dir: std::env::var("CODEGRAPH_STATE_DIR").ok(),
        xdg_state_home: std::env::var("XDG_STATE_HOME").ok(),
        home: std::env::var("HOME").ok().filter(|home| !home.is_empty()).map(Into::into),
        ..ServeEnv::default()
    };
    server_sync_route_with(
        root,
        env.state_dir.as_deref(),
        env.xdg_state_home.as_deref(),
        effective_home(&env).as_deref(),
        &request_project_sync,
    )
}

/// The route for the raw `CODEGRAPH_STATE_DIR` value `state_dir_raw`, the raw `XDG_STATE_HOME` value
/// `xdg_state_home` and the home `home`. A state dir that cannot be named (a relative variable, or neither the
/// variable, an absolute `XDG_STATE_HOME` nor a home) or does not exist has no server
/// (`NoServer`), as the fork's `builderRoute` counts an invalid state dir as no server running; otherwise
/// `request` asks its server, allowing `HELLO_TIMEOUT` for each socket's hello.
pub(super) fn server_sync_route_with(
    root: &Path,
    state_dir_raw: Option<&str>,
    xdg_state_home: Option<&str>,
    home: Option<&Path>,
    request: &dyn Fn(&ServerPaths, &Path, Duration) -> SyncRouteOutcome,
) -> SyncRouteOutcome {
    state_dir(state_dir_raw, xdg_state_home, home)
        .ok()
        .and_then(|dir| ServerPaths::for_state_dir(&dir))
        .map_or(SyncRouteOutcome::NoServer, |paths| request(&paths, root, HELLO_TIMEOUT))
}
