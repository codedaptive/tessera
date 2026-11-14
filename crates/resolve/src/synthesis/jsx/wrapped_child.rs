//! `wrapped_child`: the component a wrapper component wraps (4fdda779 callback-synthesizer.ts:2222-2246).

use ::shared::Node;

use super::jsx_child::jsx_child;
use super::imports_of::ImportsOf;
use super::jsx_file::JsxFile;
use super::is_jsx_child_kind::is_jsx_child_kind;
use super::project_import::project_import;

/// The node the name a wrapper's declaration hands it (`wrapped_component_name`) binds to, as a tag of that name
/// in the file would (`jsx_child`), but only where the file binds the name itself: a value or a component it
/// declares, or an import of a project module the index holds. Anything else names no component of the project,
/// and a namesake elsewhere is no guess worth an edge (`styled(Icon)` imported through a path no resolver follows).
pub(super) fn wrapped_child(f: &JsxFile<'_>, name: &str, imports: ImportsOf<'_>) -> Option<Node> {
    let declared = f.own_value_of(name).is_some()
        || f.ctx
            .get_nodes_in_file(f.file)
            .iter()
            .any(|n| n.name == name && is_jsx_child_kind(n.kind));
    if !declared && project_import(f.ctx, f.cfg, f.mappings(), name, f.file).is_none() {
        return None;
    }
    jsx_child(f, name, imports)
}
