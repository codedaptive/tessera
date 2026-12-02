//! `DirectoryIdentity`: what makes a directory the same directory, however its path is spelled.

/// A directory's identity, read from the filesystem with links followed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum DirectoryIdentity {
    /// The device and inode numbers; built on unix.
    // Built only by the unix `identity_of`; the comparison and its tests use it everywhere.
    #[cfg_attr(not(unix), allow(dead_code))]
    Inode { dev: u64, ino: u64 },
    /// The canonical path as a string; built off unix, where no stable inode is read.
    // Built only by the non-unix `identity_of`; the comparison and its tests use it everywhere.
    #[cfg_attr(unix, allow(dead_code))]
    Path(String),
}
