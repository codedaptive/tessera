//! `IndexPhase`: which step of a cold build a progress report is about.

/// The steps of `index_repo`, in order (the fork's `IndexProgress.phase`, without `linking`, which the fork's
/// framework passes use and Tessera has none of yet).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IndexPhase {
    /// Finding the files to index.
    Scanning,
    /// Reading and extracting files; `current` counts files handed to the writer.
    Parsing,
    /// Writing extracted files to the store; `current` counts files written.
    Storing,
    /// Resolving the stored references; `current` counts references tried.
    Resolving,
}
