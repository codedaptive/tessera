//! The environment variable that sets the housekeeping interval.

/// `CODEGRAPH_HOUSEKEEPING_INTERVAL_MS`: milliseconds between the machine server's housekeeping passes; `0` runs
/// none (`housekeeping_interval` reads its value). The fork's name, so a configuration that tunes CodeGraph tunes
/// Tessera the same way.
pub const HOUSEKEEPING_INTERVAL_ENV: &str = "CODEGRAPH_HOUSEKEEPING_INTERVAL_MS";
