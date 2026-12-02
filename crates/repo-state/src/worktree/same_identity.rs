//! `same_identity`: whether two directory identities name one directory.

use super::directory_identity::DirectoryIdentity;

/// Inodes match when device and inode are both equal. Paths match when equal after lowercasing both, since NTFS
/// ignores case. An inode never matches a path.
pub(super) fn same_identity(a: &DirectoryIdentity, b: &DirectoryIdentity) -> bool {
    match (a, b) {
        (DirectoryIdentity::Inode { dev: da, ino: ia }, DirectoryIdentity::Inode { dev: db, ino: ib }) => {
            da == db && ia == ib
        }
        (DirectoryIdentity::Path(pa), DirectoryIdentity::Path(pb)) => pa.to_lowercase() == pb.to_lowercase(),
        _ => false,
    }
}
