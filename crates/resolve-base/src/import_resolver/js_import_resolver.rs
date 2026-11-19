//! `JsImportResolver`: the import resolver of the ES-module family, with its per-run caches.

use std::cell::OnceCell;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use crate::import_path::PythonModuleIndex;
use crate::project_config::ProjectConfig;
use crate::types::ImportMapping;
use crate::types::ReExport;
use ::shared::Node;

/// Resolves a reference through its file's imports and re-exports (TypeScript, JavaScript, TSX, JSX, ArkTS, Svelte,
/// Vue, Astro), a C or C++ `#include` to the file it includes, and a Python import to the module's file or, through
/// `.py` barrels, to the definition it binds; as an
/// `ImportStrategy` it also tries a Java or Kotlin import by qualified name first, so a `ReferenceResolver` takes it
/// with `with_imports`. It holds, for one resolver run, the project's configuration and what it has read: import
/// specifiers resolved to files, each file's imports and re-exports, exported-symbol lookups, and the Python module
/// index. Build a new one after the files change; one instance serves
/// one `ResolutionContext`.
#[derive(Default)]
pub struct JsImportResolver {
    pub(super) cfg: ProjectConfig,
    pub(super) paths: RefCell<HashMap<String, Option<String>>>,
    pub(super) imports: RefCell<HashMap<String, Rc<Vec<ImportMapping>>>>,
    pub(super) re_exports: RefCell<HashMap<String, Rc<Vec<ReExport>>>>,
    pub(super) symbols: RefCell<HashMap<String, Option<Node>>>,
    /// The project's Python modules and roots, built on the first Python specifier this run resolves to a file.
    pub(super) python_modules: OnceCell<PythonModuleIndex>,
}
