//! `DartLibraries`: the memos of the Dart library model.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use super::dart_directives::DartDirectives;
use super::file_scope::FileScope;
use super::name_filter::NameFilter;
use super::namespace::Namespace;
use super::pub_package::PubPackage;

/// What the Dart library model has worked out so far, for one resolver (fork `Memo`, `dart-libraries.ts:358-372`,
/// with `FileScope`'s lazy parts as `imported` and `visible`). Paths are project-relative.
#[derive(Debug, Default)]
pub(crate) struct DartLibraries {
    /// Per file, its directives (`None`: unreadable).
    pub(super) directives: HashMap<String, Option<Arc<DartDirectives>>>,
    /// Per directory, the package of the nearest pubspec.yaml at or above it.
    pub(super) package_of_dir: HashMap<String, Option<PubPackage>>,
    /// By name, the packages holding an indexed .dart file (read on first use).
    pub(super) packages: Option<HashMap<String, Vec<PubPackage>>>,
    /// By package root and dependency name, the directories its `path:` dependencies of that name point at.
    pub(super) path_dependencies: HashMap<(String, String), Vec<String>>,
    /// By `library` name, the files declaring it (read on first use).
    pub(super) library_names: Option<HashMap<String, Vec<String>>>,
    /// Per file, its library file (`None`: unknown).
    pub(super) library_of: HashMap<String, Option<String>>,
    /// A part's parent: the file its `part of` names.
    pub(super) parent_of: HashMap<String, String>,
    /// Per library, its files.
    pub(super) members: HashMap<String, Arc<Vec<String>>>,
    /// Per library, what it exports.
    pub(super) exports: HashMap<String, Arc<Namespace>>,
    /// Per file, its scope (`None`: unknown).
    pub(super) scopes: HashMap<String, Option<Arc<FileScope>>>,
    /// Per file, by import prefix (empty for none), the libraries its imports name, each with the import's filter.
    pub(super) imported: HashMap<String, Arc<HashMap<String, Vec<(NameFilter, String)>>>>,
    /// By file, prefix and declaring file, the filters through which that prefix's imports bring the names in.
    pub(super) visible: HashMap<(String, String, String), Vec<NameFilter>>,
    /// Per file, the import prefixes its library's imports declare (`dart_import_prefixes`).
    pub(super) prefixes: HashMap<String, Arc<HashSet<String>>>,
}
