//! Exclusive command work after the machine server releases the selected project.

use ::cli_support::effective_home;
use ::cli_support::ServeEnv;
use ::server_host::control::request_project_release;
use ::host_lock::control::ReleaseOutcome;
use ::server_host::daemon::state_dir;
use ::server_host::daemon::ServerPaths;
use ::host_lock::writer::read_index_identity_at_database;
use ::host_lock::writer::with_rebuild_locks_at_database;
use std::io;
use std::path::Path;
use std::time::Duration;

/// Takes the selected database's rebuild fence, confirms server release, then holds its writer through work.
/// Both rebuild and incremental sync use the same home discovery and bounded release sequence.
pub(super) fn with_released_index_writer<T>(
    root: &Path,
    db_path: &Path,
    env: &ServeEnv,
    work: impl FnOnce() -> io::Result<T>,
) -> io::Result<T> {
    let state = state_dir(env.state_dir.as_deref(), env.xdg_state_home.as_deref(), effective_home(env).as_deref());
    let paths = ServerPaths::for_state_dir(&state.map_err(io::Error::other)?);
    // The folder `database_path` chose `db_path` by, so a copied holder is judged against that folder.
    let folder = ::host_lock::writer::process_index_folder();
    with_rebuild_locks_at_database(root, db_path, folder.as_deref(), || read_index_identity_at_database(db_path), |real| {
        // The fork allows 20 s for active calls and the builder to release the project.
        paths.as_ref().map_or(ReleaseOutcome::NoServer, |paths| {
            request_project_release(paths, real, Duration::from_secs(20))
        })
    }, || work().map_err(|error| error.to_string())).map_err(io::Error::other)
}
