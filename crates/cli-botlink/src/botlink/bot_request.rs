//! A parsed botLink command line.

use super::BotVerb;
use std::path::PathBuf;

/// What `tessera botlink` was asked to do: the operation, and the server socket `--socket` named (already
/// checked to be a local Unix socket path), or None to find or start the machine server of the state dir.
#[derive(Debug, Clone, PartialEq)]
pub struct BotRequest {
    pub verb: BotVerb,
    pub socket: Option<PathBuf>,
}
