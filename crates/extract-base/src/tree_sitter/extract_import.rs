//! Import nodes and references (f2b04c92 tree-sitter.ts extractImport 4768-4955). A hook that handles the statement
//! feeds the common node and reference path; one that declines leaves only the pinned multi-import cases; with no hook,
//! those cases come first and the statement itself is the fallback node.

use super::{ExtractorContext, ImportHookOutcome, NodeExtra, WalkSource};
use ::source_files::js::js_trim_units;
use ::shared::NodeKind;
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    pub fn extract_import(&mut self, node: Node) {
        let statement_source = self.import_source(node);
        let units: Vec<u16> = statement_source[self.layer.byte_range(node)].encode_utf16().collect();
        let statement = String::from_utf16_lossy(js_trim_units(&units));
        // As-written text, sliced at parsed-text UTF-8 offsets: right where pre_parse keeps UTF-8 lengths.
        let statement_source = WalkSource { text: statement_source, layer: self.layer };
        let outcome = self
            .extractor
            .hooks()
            .extract_import(node, &statement_source, self);
        let absent = match outcome {
            ImportHookOutcome::Handled(info) => {
                self.extract_hooked_import(node, info);
                return;
            }
            ImportHookOutcome::Declined => false,
            ImportHookOutcome::Absent => true,
        };
        if self.extract_inline_imports(node, &statement) || !absent {
            return;
        }
        self.create_node(
            NodeKind::Import,
            &statement,
            node,
            NodeExtra {
                signature: Some(statement.clone()),
                ..NodeExtra::default()
            },
        );
    }
}
