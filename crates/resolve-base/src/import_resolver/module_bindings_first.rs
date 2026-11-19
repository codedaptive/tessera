//! `module_bindings_first`: a JS-family file's own bindings ahead of the members that share their name.

use super::is_js_family_file::is_js_family_file;
use ::shared::Node;

/// `nodes` with the module's own bindings (`qualified_name == name`) first, then the members of something else in the
/// file (`Box::one`), each group in input order; a file outside the JS family keeps `nodes` as given. Extraction marks
/// an object's member exported, so it can share a name with what an export clause or default export means; it stays
/// the last answer because `const { f } = d` gives `f` no node but `d::f` (fork `moduleBindingsFirst`,
/// import-resolver.ts:323-327 at 4fdda779).
pub fn module_bindings_first(file_path: &str, nodes: Vec<Node>) -> Vec<Node> {
    if !is_js_family_file(file_path) {
        return nodes;
    }
    let (mut own, members): (Vec<Node>, Vec<Node>) =
        nodes.into_iter().partition(|n| n.qualified_name == n.name);
    own.extend(members);
    own
}
