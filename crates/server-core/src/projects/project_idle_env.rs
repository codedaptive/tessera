//! The environment variable that overrides the project idle timeout.

/// `CODEGRAPH_PROJECT_IDLE_TIMEOUT_MS`: milliseconds a project may go unused before it is closed; `0` never
/// closes one. The fork's name, so a configuration that tunes CodeGraph tunes Tessera the same way.
pub const PROJECT_IDLE_ENV: &str = "CODEGRAPH_PROJECT_IDLE_TIMEOUT_MS";
