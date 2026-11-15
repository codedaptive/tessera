//! Test support: a root's canonical spelling as the registry stores it.

use std::fs;
use std::path::Path;

pub fn root_string(root: &Path) -> String {
    fs::canonicalize(root).unwrap().to_string_lossy().into_owned()
}
