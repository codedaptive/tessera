//! `Harness::id`: the harness's name on the command line and in the manifest.

use super::harness::Harness;

impl Harness {
    pub fn id(self) -> &'static str {
        match self {
            Harness::Claude => "claude",
            Harness::Codex => "codex",
            Harness::Cursor => "cursor",
        }
    }
}
