//! Writing or removing one root's layer record.
//! Proved by zit_base_and_kind_round_trip in crates/tessera/tests/sync/builder_register_project.rs.

use super::{layer_path, write_record::write_record, ProjectLayer};
use std::io;
use std::os::unix::fs::DirBuilderExt;
use std::path::Path;

/// Some: writes `layer` atomically (`write_record`) to the root's `layer_path`, creating its folder (0700) first.
/// None: removes that file; a missing file is fine. Any other failure is returned.
pub(super) fn store_layer(state_dir: &Path, canonical_root: &str, layer: Option<&ProjectLayer>) -> io::Result<()> {
    let file = layer_path(state_dir, canonical_root);
    match layer {
        Some(layer) => {
            if let Some(dir) = file.parent() {
                std::fs::DirBuilder::new().recursive(true).mode(0o700).create(dir)?;
            }
            write_record(&file, layer)
        }
        None => match std::fs::remove_file(&file) {
            Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
            _ => Ok(()),
        },
    }
}
