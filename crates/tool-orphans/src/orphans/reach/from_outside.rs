//! `from_outside`: whether a reach answer's caller may sit outside what the asker's folder holds (server spec
//! rule 60, `from_outside`).

use super::FolderShape;

/// True when one of rule 60's conditions holds: `runtime_or_external` (the symbol is an entry point, or implements a
/// member outside the index); the folder is sparse with no base, so a caller in a path it does not hold cannot be
/// ruled out (rule 3); or the folder has a base and `use_not_held` (a use sits in a path the folder does not hold,
/// which the base answers for, rule 11).
///
/// Not built: rule 60's workspace-boundary condition (a use in another Cargo crate of the crate graph the Rust
/// resolver reads, or in another package of the workspace the JavaScript resolver reads). It waits for resolve's
/// module-path API (order resolve-xiu-module-path) and is added here as one more argument once that is on develop.
pub fn from_outside(shape: &FolderShape, use_not_held: bool, runtime_or_external: bool) -> bool {
    runtime_or_external || (shape.sparse && !shape.has_base) || (shape.has_base && use_not_held)
}
