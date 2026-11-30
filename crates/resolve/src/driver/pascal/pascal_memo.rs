//! `PascalMemo`: everything the Pascal scope rules read, kept for one resolver run.

use std::cell::{OnceCell, RefCell};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use ::shared::Node;

use super::{FileOutline, RoutineHeader, ScopeFound};

/// Answers kept by key: a file path, a node id, or a key the lookup builds from both and a lowercased name.
type Memo<T> = RefCell<HashMap<String, T>>;

/// The Pascal scope rules' memos for one `ResolutionContext` (the fork's `Memos`, pascal-scope.ts:622-665, plus
/// `declaredSupertypes`' memo, name-matcher.ts:23120-23131). The name index, the routine names, the generic types
/// and the project's files are read once; every other field keeps one lookup's answers by its key. `clear` empties
/// them all after the files change.
#[derive(Default)]
pub(crate) struct PascalMemo {
    pub(super) names: OnceCell<HashMap<String, Vec<Node>>>,
    pub(super) routine_names: OnceCell<HashSet<String>>,
    pub(super) generic_types: OnceCell<HashMap<String, Vec<Node>>>,
    pub(super) project_files: OnceCell<HashMap<String, Vec<String>>>,
    pub(super) source_files: OnceCell<Vec<String>>,
    pub(super) in_scope: Memo<Option<ScopeFound>>,
    pub(super) nested_in_scope: Memo<Option<ScopeFound>>,
    pub(super) routine_nodes: Memo<Option<Node>>,
    pub(super) routine_qns: Memo<bool>,
    pub(super) class_of_routine: Memo<Option<Node>>,
    pub(super) class_by_qn: Memo<Option<Node>>,
    pub(super) class_by_name: Memo<Option<Node>>,
    pub(super) hierarchy: Memo<Option<Node>>,
    pub(super) member_types: Memo<Option<Node>>,
    pub(super) ancestors: Memo<Rc<[Node]>>,
    pub(super) supertypes: Memo<Rc<[String]>>,
    pub(super) used_files: Memo<Rc<[String]>>,
    pub(super) own_files: Memo<Rc<[String]>>,
    pub(super) unit_file_sets: Memo<Rc<[String]>>,
    pub(super) includes: Memo<Rc<[String]>>,
    pub(super) includers: Memo<Option<String>>,
    pub(super) unit_files: Memo<Option<String>>,
    pub(super) keywords: Memo<Option<&'static str>>,
    pub(super) procedural: Memo<bool>,
    pub(super) headers: Memo<Rc<[RoutineHeader]>>,
    pub(super) outlines: Memo<Rc<FileOutline>>,
}
