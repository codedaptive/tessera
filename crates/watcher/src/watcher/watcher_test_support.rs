//! Test support for the watcher's unit tests: a state over a temp root that records its change sets, a fake OS
//! watch, and event builders.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use notify::{Event, EventKind, RecursiveMode, WatcherKind};

use super::shared_status::SharedStatus;
use super::watch_state::WatchState;
use super::{ChangeSet, WatchOptions};

pub(super) type Emitted = Arc<Mutex<Vec<ChangeSet>>>;

/// A state for `root` (canonical) with `debounce`, no OS watch, and every emitted change set collected.
pub(super) fn state_for(root: &Path, debounce: Duration) -> (WatchState, Emitted) {
    let emitted: Emitted = Arc::default();
    let sink = emitted.clone();
    let options = WatchOptions { debounce, ..WatchOptions::default() };
    let state = WatchState::new(root, &options, Box::new(move |set| sink.lock().unwrap().push(set)), Arc::new(SharedStatus::default()));
    (state, emitted)
}

/// An event of `kind` on `paths`.
pub(super) fn event(kind: EventKind, paths: &[PathBuf]) -> notify::Result<Event> {
    Ok(Event { kind, paths: paths.to_vec(), attrs: Default::default() })
}

/// An I/O error with OS code `code`, as `notify` reports a failed watch.
pub(super) fn os_error(code: i32) -> notify::Error {
    notify::Error::io(std::io::Error::from_raw_os_error(code))
}

/// A fake OS watch: records what it watches and unwatches, and fails a watch with `fail(path)` when that says so.
pub(super) struct FakeWatcher {
    pub(super) log: Arc<Mutex<Vec<String>>>,
    pub(super) fail: Box<dyn Fn(&Path) -> Option<notify::Error> + Send>,
}

pub(super) fn fake_watcher(fail: impl Fn(&Path) -> Option<notify::Error> + Send + 'static) -> (Box<FakeWatcher>, Arc<Mutex<Vec<String>>>) {
    let log: Arc<Mutex<Vec<String>>> = Arc::default();
    (Box::new(FakeWatcher { log: log.clone(), fail: Box::new(fail) }), log)
}

impl notify::Watcher for FakeWatcher {
    fn new<F: notify::EventHandler>(_: F, _: notify::Config) -> notify::Result<Self> {
        Ok(FakeWatcher { log: Arc::default(), fail: Box::new(|_| None) })
    }

    fn watch(&mut self, path: &Path, mode: RecursiveMode) -> notify::Result<()> {
        if let Some(error) = (self.fail)(path) {
            return Err(error);
        }
        self.log.lock().unwrap().push(format!("watch {} {mode:?}", path.display()));
        Ok(())
    }

    fn unwatch(&mut self, path: &Path) -> notify::Result<()> {
        self.log.lock().unwrap().push(format!("unwatch {}", path.display()));
        Ok(())
    }

    fn kind() -> WatcherKind {
        WatcherKind::NullWatcher
    }
}
