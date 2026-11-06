//! Import attributes name a module; include directives name their header file.

use super::{atom_text, collapsed_text};
use ::source_files::js::js_trim_units;
use ::extract_base::tree_sitter::ImportInfo;
use ::tree_sitter::Node;

pub(crate) fn erlang_import(node: Node, source: &str) -> Option<ImportInfo> {
    if node.kind() == "import_attribute" {
        return node.child_by_field_name("module").map(|module| ImportInfo {
            module_name: atom_text(module, source),
            signature: collapsed_text(&source[node.byte_range()], 200),
            handled_refs: false,
        });
    }
    let file = node.child_by_field_name("file")?;
    let module_name = source[file.byte_range()]
        .strip_prefix('"')
        .unwrap_or(&source[file.byte_range()]);
    let module_name = module_name.strip_suffix('"').unwrap_or(module_name);
    if module_name.is_empty() {
        return None;
    }
    Some(ImportInfo {
        module_name: module_name.to_string(),
        signature: String::from_utf16_lossy(js_trim_units(
            &source[node.byte_range()].encode_utf16().collect::<Vec<_>>(),
        )),
        handled_refs: false,
    })
}
