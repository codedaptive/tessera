//! `BuildProgress: From<&IndexProgress>` and `IndexProgress: From<BuildProgress>`: the one place a build's progress
//! report maps to the wire and back.

use super::BuildProgress;
use ::index::IndexProgress;

impl From<&IndexProgress> for BuildProgress {
    /// Copies the phase, the counts and the file as they are.
    fn from(progress: &IndexProgress) -> BuildProgress {
        BuildProgress {
            phase: progress.phase,
            current: progress.current,
            total: progress.total,
            current_file: progress.current_file.clone(),
        }
    }
}

impl From<BuildProgress> for IndexProgress {
    /// Moves the phase, the counts and the file back as they are.
    fn from(progress: BuildProgress) -> IndexProgress {
        IndexProgress {
            phase: progress.phase,
            current: progress.current,
            total: progress.total,
            current_file: progress.current_file,
        }
    }
}
