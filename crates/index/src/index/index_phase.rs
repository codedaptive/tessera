//! `IndexPhase`: which step of a cold build a progress report is about.

/// The steps of `index_repo`, in order (the fork's `IndexProgress.phase`).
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
    /// Synthesizing callback edges after resolution (the fork's `linking`); `current` counts synthesis steps done,
    /// `total` is the step count.
    Linking,
}
