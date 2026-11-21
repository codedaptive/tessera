//! `CMacroRenameMemo`: the names C and C++ macros rename, read once for one resolver.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};

/// The rename index (the fork's per-context `MEMO`, c-macro-renames.ts:22-31): `headers`, every header's renamed
/// names from one pass, read on the first ask; `sources`, each source file's own, read when a name in it is first
/// asked about. A source file's names stay its own, where the fork adds them to one index, so an answer never depends
/// on which file was asked about first. A resolver owns one; `clear` drops it, as the fork's `clearCMacroRenames`
/// (:33-35) does.
#[derive(Default)]
pub(crate) struct CMacroRenameMemo {
    pub(super) headers: RefCell<Option<HashSet<String>>>,
    pub(super) sources: RefCell<HashMap<String, HashSet<String>>>,
}
