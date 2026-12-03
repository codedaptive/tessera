//! `is_stated_default_export`: whether a node is what its own file says it default-exports.

use super::common_js_default::CommonJsDefault;
use super::common_js_default_export::common_js_default_export;
use super::is_declaration_file::is_declaration_file;
use super::is_js_family_file::is_js_family_file;
use super::stated_default::StatedDefault;
use super::stated_default_export::stated_default_export;
use crate::context::ResolutionContext;
use ::shared::Node;
use ::shared::NodeKind;

/// Whether `node` is what its file says it default-exports: in a file outside the JavaScript family, a single-file
/// component; in a declaration file, anything; else the node an `export default` statement declares or names, or, with
/// no such node, the name `module.exports` is set to. Anything else a default import lands on is the guess at the
/// module's first export (fork `isStatedDefaultExport`, import-resolver.ts:369-374 at 4fdda779).
pub fn is_stated_default_export(node: &Node, ctx: &dyn ResolutionContext) -> bool {
    if !is_js_family_file(&node.file_path) {
        return node.kind == NodeKind::Component;
    }
    if is_declaration_file(&node.file_path) {
        return true;
    }
    match stated_default_export(&node.file_path, ctx) {
        StatedDefault::Node(stated) => stated.id == node.id,
        _ => {
            common_js_default_export(&node.file_path, ctx)
                == Some(CommonJsDefault::Name(node.name.clone()))
        }
    }
}
