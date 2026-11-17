//! The reference object literal the fork's tag walk writes for a supertype or an include.

use super::CfmlExtractor;
use ::extract_base::markup::bare_ref;
use ::shared::EdgeKind;
use ::shared::UnresolvedReference;

impl CfmlExtractor<'_> {
    /// A `kind` reference from `from` to `name` at the start of `syntax`, carrying the file's path and language.
    pub(super) fn file_ref(&self, from: &str, name: String, kind: EdgeKind, syntax: ::tree_sitter::Node) -> UnresolvedReference {
        let (line, column) = self.position(syntax.start_position(), syntax.start_byte());
        let mut reference = bare_ref(from, name, kind, line, column);
        reference.file_path = Some(self.file_path.to_string());
        reference.language = Some(self.language);
        reference
    }
}
