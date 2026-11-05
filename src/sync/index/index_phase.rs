//! `IndexPhase`: which step of a cold build a progress report is about.

/// The phases reported by `index_repo` (the fork's `IndexProgress.phase`); parsing and storing can interleave.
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
    /// Synthesizing callback edges after resolution; `current` is 0 at the start and `total` on success.
    Linking,
}
