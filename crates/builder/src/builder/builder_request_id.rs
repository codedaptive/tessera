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
            | BuilderRequest::Release { id, .. }
            | BuilderRequest::Fence { id, .. }
            | BuilderRequest::Drain { id, .. }
            | BuilderRequest::Unfence { id, .. }
            | BuilderRequest::CleanUpQueue { id }
            | BuilderRequest::RunMaintenance { id } => *id,
        }
    }
}
