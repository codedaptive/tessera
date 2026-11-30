//! Registering a root (fork 4fdda779 project-registry.ts:261-283).

use super::{
    layer_path, merge_layer::merge_layer, merge_record, now_iso::now_iso, parse_record, project_layer_of,
    record_lock_wait::LOCK_WAIT, record_path, store_layer::store_layer, with_record_lock,
    write_record::write_record, ProjectLayer, RegisterOptions, RegisteredProject,
};
use shared::git::canonical_path;
use std::io;
use std::path::Path;

/// Registers `root` (by its canonical path) or updates its record by `opts` (`merge_record`), as one
/// read-modify-write under the record lock, and returns the record written. Idempotent, and never clears a bit. A
/// record that does not parse, or names another root, is replaced by a new one (the fork keeps the latter, setting its
/// root; here it is read through `parse_record`, as `registered_project_of` reads it). `opts.kind` and `opts.base`
/// go to the root's layer record (`merge_layer` over `project_layer_of`, stored at `layer_path`), never the record's
/// fields. A root's kind and base are fixed at registration: a registration that would change them, or that
/// `merge_layer` refuses otherwise, returns its InvalidInput error before the record or the layer is written.
///
/// A layer file that exists but cannot be read (it does not parse, names another root, or whether it exists cannot
/// be told) is left as it is: a registration with no kind and no base writes the record only, and one naming a kind
/// or a base is refused (InvalidInput) with nothing written. A layer is written before the record, and registration
/// never removes a layer, so a failure between the two leaves a layer file in place and `copy_in_applies` refusing.
/// The registry decides whether teardown may delete an index, so a failure to write is returned, never swallowed.
/// The base is taken as given; `register_project_over` is the registration that checks it.
pub fn register_project(
    state_dir: &Path,
    root: &Path,
    opts: &RegisterOptions,
) -> io::Result<RegisteredProject> {
    let canonical = canonical_path(root).to_string_lossy().into_owned();
    with_record_lock(state_dir, &canonical, LOCK_WAIT, || {
        let file = record_path(state_dir, &canonical);
        let existing = std::fs::read_to_string(&file)
            .ok()
            .and_then(|text| parse_record(&text, &canonical));
        let layer = layer_after(state_dir, root, &canonical, existing.is_some(), opts)?;
        if let Some(layer) = &layer {
            store_layer(state_dir, &canonical, Some(layer))?;
        }
        let rec = merge_record(existing, &canonical, opts, &now_iso());
        write_record(&file, &rec)?;
        Ok(rec)
    })
}

/// The layer a registration writes: Some(the layer, written before the record), or None when there is nothing to
/// write (the root has no layer, or its layer file cannot be read and is left as it is). A registration naming a kind
/// or a base over an unreadable layer file is refused.
fn layer_after(
    state_dir: &Path,
    root: &Path,
    canonical: &str,
    registered: bool,
    opts: &RegisterOptions,
) -> io::Result<Option<ProjectLayer>> {
    let readable = project_layer_of(state_dir, root);
    if readable.is_some() || matches!(layer_path(state_dir, canonical).try_exists(), Ok(false)) {
        return merge_layer(readable, registered, canonical, opts);
    }
    if opts.kind.is_none() && opts.base.is_none() {
        return Ok(None);
    }
    Err(io::Error::new(
        io::ErrorKind::InvalidInput,
        format!("the layer record of {canonical} cannot be read"),
    ))
}
