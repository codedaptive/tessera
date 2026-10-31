//! The watcher's degrade and warning texts, word for word from the fork (Tessera's output text matches it).

/// Watch resources exhausted, at start or at run time.
pub(super) const EXHAUSTION_REASON: &str = "OS watch/file limit exhausted; auto-sync disabled. Run `codegraph sync` \
     (or install git sync hooks) to refresh the graph after changes.";

/// The project folder itself went away while watched.
pub(super) const ROOT_GONE_REASON: &str = "The project folder was deleted or moved away while watched; auto-sync \
     disabled. Run `codegraph sync` once it is back to refresh the graph.";

/// Linux inotify watch budget spent: a warning, not a degrade, so it names the kernel knob to raise.
pub(super) const INOTIFY_LIMIT_REASON: &str = "Linux inotify watch limit reached (fs.inotify.max_user_watches); live \
     watching now covers only part of the project, so edits in unwatched directories will not auto-sync. Raise the \
     limit (e.g. `sudo sysctl fs.inotify.max_user_watches=1048576`, persisted in /etc/sysctl.d) and restart, or run \
     `codegraph sync` (or install git sync hooks) to refresh.";
