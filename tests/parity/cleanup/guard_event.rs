//! Steps recorded by the actual owning boundary, including exit proof before deletion and path-bearing retention.
use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq)]
pub enum GuardEvent {
    Signal(u32),
    GroupExited(u32),
    ExitProved(u32),
    Deleted(PathBuf),
    Retained(PathBuf, String),
}
