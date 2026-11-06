//! `listen_for_stop`: the builder's stop source and its watcher, set up before `builder.pid` is claimed.

use std::sync::mpsc::Sender;
use std::sync::Arc;

use super::install_stop_signals::install_stop_signals;
use super::process_event::ProcessEvent;
use super::watch_stop_signal::watch_stop_signal;

/// Watches `stop_signal`, or the process's SIGTERM and SIGINT when it is `None` (`install_stop_signals`), sending
/// one `Signalled` into `events` when it fires. Returns the watcher's guard, the handlers' guard, and the polled
/// source itself, so a caller can read a signal the watcher has not polled yet. The tuple drops the watcher first,
/// and the handlers stay installed until the run returns. `Err` is the line to log when the handlers cannot be
/// installed or the watcher cannot start.
pub(super) fn listen_for_stop(
    stop_signal: Option<Arc<dyn Fn() -> bool + Send + Sync>>,
    events: Sender<ProcessEvent>,
) -> Result<(impl Drop, Option<impl Drop>, Arc<dyn Fn() -> bool + Send + Sync>), String> {
    let (handlers, source) = match stop_signal {
        Some(source) => (None, source),
        None => {
            let (handlers, source) = install_stop_signals();
            let handlers = handlers.map_err(|e| format!("cannot install the builder's stop signal handlers: {e}"))?;
            (Some(handlers), source)
        }
    };
    let watch =
        watch_stop_signal(source.clone(), events).map_err(|e| format!("cannot watch for the builder's stop signal: {e}"))?;
    Ok((watch, handlers, source))
}
