//! `OwnFile`: a file a seed wrote into the target, as it wrote it.

/// The file's device, inode and bytes when the seed wrote it (the fork's `OwnFile`, seed.ts:565-576). A failed
/// seed removes the file only while all three still match (`still_own`), so a file another process put at the same
/// name since (its own `.gitignore`, the WAL of a database it installed) is never taken for the seed's. Off unix no
/// `OwnFile` is ever read (`OwnFile::read` is None), so a failed seed removes neither file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OwnFile {
    pub dev: u64,
    pub ino: u64,
    pub content: Vec<u8>,
}
