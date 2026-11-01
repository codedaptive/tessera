//! `ProcessEvent`: what the builder process's main loop hears.

/// A request line read from stdin, or the end of the server's pipe: stdin reached its end or failed, or a message
/// could not be written to stdout (the fork's `disconnect` event, and its failed `send`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum ProcessEvent {
    Line(String),
    Closed,
}
