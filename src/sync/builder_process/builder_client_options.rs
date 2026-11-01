//! `BuilderClientOptions`: how the server's builder client starts the builder.

use std::ffi::OsString;
use std::path::PathBuf;
use std::sync::Arc;

use super::BuilderClientTimings;

/// The builder's command line and the client's waits. `BuilderClientOptions::new` gives `<program> builder` on the
/// fork's timings, logging to stderr.
#[derive(Clone)]
pub struct BuilderClientOptions {
    /// The executable the builder runs as: the `tessera` binary itself (`std::env::current_exe()`).
    pub program: PathBuf,
    /// Its arguments: `["builder"]`, the subcommand that calls `run_builder`.
    pub args: Vec<OsString>,
    /// Variables set for the builder on top of this process's environment, which it inherits as the fork's does.
    pub envs: Vec<(OsString, OsString)>,
    pub timings: BuilderClientTimings,
    /// One diagnostic line: a builder that exited, a request that failed.
    pub log: Arc<dyn Fn(&str) + Send + Sync>,
}
