//! `KitRepo`: a Moot Kit repository linked by this build.

use std::path::PathBuf;

/// One `name|release|path` entry in `TESSERA_KIT_REPOS` (`record_kit_repos` in crates/builder-process/build.rs).
/// The release may be `unknown` when the build could not obtain a tag; checking for newer releases then reports that
/// as an error.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KitRepo {
    pub name: String,
    pub release: String,
    pub path: PathBuf,
}
