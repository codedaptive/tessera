//! `process_env`: one variable of this process's environment.

/// The job's knob lookup: the value of `name` in this process's environment, `None` when it is unset or not
/// Unicode.
pub(super) fn process_env(name: &str) -> Option<String> {
    std::env::var(name).ok()
}
