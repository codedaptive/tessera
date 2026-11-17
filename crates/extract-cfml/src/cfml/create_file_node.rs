//! The fork's `createFileNode` (cfml-extractor.ts).

use super::CfmlExtractor;
use ::extract_base::markup::markup_file_node;
use ::source_files::js::js_view;

impl CfmlExtractor<'_> {
    /// Adds the tag-based file's own file node, spanning the whole source, and returns its id. A tag-based file
    /// needs it made here: the tag walk has no other source of one, unlike a bare-script file, which takes the
    /// walker's. Named after the path's last `/` or `\` segment (the whole path when that is empty).
    pub(super) fn create_file_node(&mut self) -> String {
        let units: Vec<u16> = self.source.encode_utf16().collect();
        let mut node = markup_file_node(self.file_path, &js_view(&units), self.language, self.now);
        node.name = self.file_path.rsplit(['/', '\\']).next().filter(|s| !s.is_empty()).unwrap_or(self.file_path).to_string();
        let id = node.id.clone();
        self.result.nodes.push(node);
        id
    }
}
