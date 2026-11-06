//! `is_js_path_import_ref`: an `imports` reference that names a module by path.

use super::is_js_path_specifier::is_js_path_specifier;
use crate::resolve::import_path::is_esm_language;
use crate::resolve::types::UnresolvedRef;
use crate::shared::{EdgeKind, ReferenceKind};

/// A JS/TS `imports` reference that names a module by path, from a script or from a Vue, Svelte or Astro component's.
/// It names a FILE, not a symbol, so it skips the resolver's name-exists pre-filter: a CommonJS `require('./x')` has no
/// import node of that name to pass it.
pub fn is_js_path_import_ref(r: &UnresolvedRef) -> bool {
    r.reference_kind == ReferenceKind::Edge(EdgeKind::Imports)
        && is_esm_language(r.language)
        && is_js_path_specifier(&r.reference_name)
}
