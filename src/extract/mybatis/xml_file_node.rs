//! `xml_file_node`: the fork's `MyBatisExtractor.createFileNode`.

use super::super::js::line_ranges;
use crate::ids::node_id;
use crate::shared::{Language, Node, NodeKind};

/// The file node of an XML file at `file_path` whose comment-stripped text has `js_view` `view`. Its id is the
/// hashed `node_id(path, "file", path, 1)`, not the kernel's `file:<path>`; its name is the path's last `/` segment
/// (the whole path when that is empty); it ends on the text's last line (split at `\n`), at that line's length in
/// UTF-16 units.
pub(crate) fn xml_file_node(file_path: &str, view: &[u8], updated_at: i64) -> Node {
    let lines = line_ranges(view);
    let (last_start, last_end) = lines.last().copied().unwrap_or((0, 0));
    let name = file_path.rsplit('/').next().filter(|s| !s.is_empty()).unwrap_or(file_path);
    Node {
        id: node_id(file_path, "file", file_path, 1),
        kind: NodeKind::File,
        name: name.to_string(),
        qualified_name: file_path.to_string(),
        file_path: file_path.to_string(),
        language: Language::Xml,
        start_line: 1,
        end_line: u32::try_from(lines.len().max(1)).unwrap_or(u32::MAX),
        start_column: 0,
        end_column: u32::try_from(last_end - last_start).unwrap_or(u32::MAX),
        docstring: None,
        signature: None,
        visibility: None,
        is_exported: None,
        is_async: None,
        is_static: None,
        is_abstract: None,
        decorators: None,
        type_parameters: None,
        return_type: None,
        updated_at,
    }
}
