//! `Display` for `BuilderQueueError`: one line a log or a status call can show.

use std::fmt;

use super::BuilderQueueError;

impl fmt::Display for BuilderQueueError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BuilderQueueError::Stopping => write!(f, "the index builder is stopping"),
            BuilderQueueError::Busy { path } => {
                write!(f, "another index builder holds the queue at {}", path.display())
            }
            BuilderQueueError::InvalidPath { path } => {
                write!(f, "the queue path {} is not valid UTF-8", path.display())
            }
            BuilderQueueError::Kit(message) => write!(f, "builder queue: {message}"),
            BuilderQueueError::NotRunning { id } => write!(f, "job {id} is not the running job"),
        }
    }
}

impl std::error::Error for BuilderQueueError {}
