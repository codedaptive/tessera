//! `WorkerMessage`: what reaches the watcher's thread.

/// From the OS watch (an event or an error) or from the handle (stop).
pub(super) enum WorkerMessage {
    Event(notify::Result<notify::Event>),
    Stop,
}
