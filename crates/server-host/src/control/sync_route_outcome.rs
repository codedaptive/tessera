//! `SyncRouteOutcome`: what came of asking the running server to sync one project.

/// The answer to `request_project_sync`, as the fork's routed sync tells them apart.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SyncRouteOutcome {
    /// The server's builder synced the project.
    Synced,
    /// A server answered but synced nothing, for the reason given; the caller syncs in process.
    NotRouted(String),
    /// No server answered on any candidate socket; the caller syncs in process.
    NoServer,
    /// Another writer holds the project's lock (the server's `LockUnavailableError`), with its message.
    LockContended(String),
    /// The sync failed, or the connection ended before its answer (the sync may have run or still be running,
    /// so the caller does not sync it again), with the message to show.
    Failed(String),
}
