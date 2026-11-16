//! The Python class a name refers to from a given file.

use ::resolve_base::context::ResolutionContext;
use ::shared::Node;
use ::shared::NodeKind;

/// The one class named `name` declared in `file_path`, or `None` when there is none or more than one (fork
/// `pythonRefClass`, name-matcher.ts:430-431). The fork's import branch (:414-428) is not ported: Python import
/// mappings are not extracted yet, so a name bound by an import is looked up in the file like any other.
pub(crate) fn python_ref_class(name: &str, file_path: &str, ctx: &dyn ResolutionContext) -> Option<Node> {
    let mut classes = ctx
        .get_nodes_by_name(name)
        .into_iter()
        .filter(|n| n.kind == NodeKind::Class && n.file_path == file_path);
    let first = classes.next()?;
    classes.next().is_none().then_some(first)
}
