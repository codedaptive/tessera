//! `GoPackages`: what Go package lookups have read, for one resolver run.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use super::{GoDotImports, GoImport, GoModule};

/// The memo behind Go package lookups (the fork keeps these on its resolver, `src/resolution/index.ts:791-828,
/// 1241-1250`, and per context in `src/resolution/name-matcher.ts:26742-26763`). One instance serves one
/// `ResolutionContext`; `GoMemo::clear` resets it after the files change.
#[derive(Default)]
pub(crate) struct GoPackages {
    /// Per directory walked: the nearest module at or above it (`None` when there is none).
    pub(super) module_by_dir: RefCell<HashMap<String, Option<Rc<GoModule>>>>,
    /// The project's modules, read once.
    pub(super) modules: RefCell<Option<Rc<Vec<GoModule>>>>,
    /// Per import path and importing module's directory: the package's project directory.
    pub(super) package_dirs: RefCell<HashMap<String, Option<String>>>,
    /// Per file: the names its imports bind.
    pub(super) imports: RefCell<HashMap<String, Rc<Vec<GoImport>>>>,
    /// Per file: its lines (`None` for a file that cannot be read).
    pub(super) lines: RefCell<HashMap<String, Option<Rc<Vec<String>>>>>,
    /// Per file: the packages it dot-imports.
    pub(super) dot_imports: RefCell<HashMap<String, Rc<GoDotImports>>>,
}
