//! `BuilderClientOptions::new`: the real settings.

use std::path::PathBuf;
use std::sync::Arc;

use super::{BuilderClientOptions, BuilderClientTimings};

impl BuilderClientOptions {
    /// `<program> builder`, no extra variables, the fork's timings, and diagnostics to stderr as
    /// `[Ting MCP] <line>` (the client prefix for the server's lines).
    pub fn new(program: impl Into<PathBuf>) -> BuilderClientOptions {
        BuilderClientOptions {
            program: program.into(),
            args: vec!["builder".into()],
            envs: Vec::new(),
            timings: BuilderClientTimings::default(),
            log: Arc::new(|line: &str| eprintln!("[Ting MCP] {line}")),
        }
    }
}
