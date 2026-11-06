//! `ProcessEvent`: what the builder process's main loop hears.

/// A stdin request, a closed server pipe (EOF, read failure or failed send), or the process's stop signal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum ProcessEvent {
    Line(String),
    Closed,
    Signalled,
}
