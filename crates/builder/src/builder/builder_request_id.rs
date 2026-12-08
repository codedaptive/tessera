//! `BuilderRequest::id`: the id a reply carries back.

use super::BuilderRequest;

impl BuilderRequest {
    /// The request's `id`, which its one reply repeats.
    pub fn id(&self) -> u64 {
        match self {
            BuilderRequest::Ensure { id, .. }
            | BuilderRequest::SeedWorktree { id, .. }
            | BuilderRequest::CaughtUp { id, .. }
            | BuilderRequest::Sync { id, .. }
            | BuilderRequest::SyncPaths { id, .. }
            | BuilderRequest::CatchUpLayer { id, .. }
            | BuilderRequest::Release { id, .. }
            | BuilderRequest::CleanUpQueue { id }
            | BuilderRequest::RunMaintenance { id }
            | BuilderRequest::Register { id, .. }
            | BuilderRequest::Init { id, .. }
            | BuilderRequest::Index { id, .. }
            | BuilderRequest::RemoveIndex { id, .. } => *id,
        }
    }
}
