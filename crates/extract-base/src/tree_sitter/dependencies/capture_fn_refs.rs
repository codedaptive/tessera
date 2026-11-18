//! Capture value-shaped candidates now; forward definitions and imports gate them at file completion.

use super::{
    super::ExtractorContext, candidate_values, fn_ref_rule, function_ref_spec, normalize_fn_value,
    FnRefCandidate,
};
use crate::markup::bare_ref;
use ::shared::EdgeKind;
use ::shared::ReferenceKind;
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    pub fn capture_fn_refs(&mut self, node: Node) {
        let Some(spec) = function_ref_spec(self.extractor.language()) else {
            return;
        };
        let Some((mode, field)) = fn_ref_rule(self.extractor.language(), node.kind()) else {
            return;
        };
        let Some(owner) = self.node_stack.last().cloned() else {
            return;
        };
        if !self
            .dependencies
            .captured
            .insert((node.id(), owner.clone()))
        {
            return;
        }
        for value in candidate_values(node, mode, field, &self.walk_source()) {
            let explicit = !spec.ids.contains(&value.kind());
            for (name, syntax, skip_gate) in normalize_fn_value(value, &spec, &self.walk_source(), 0) {
                if name.is_empty()
                    || matches!(
                        name.as_str(),
                        "this"
                            | "self"
                            | "super"
                            | "null"
                            | "nil"
                            | "true"
                            | "false"
                            | "undefined"
                            | "new"
                            | "NULL"
                            | "nullptr"
                            | "None"
                    )
                {
                    continue;
                }
                let (line, column) =
                    self.position(self.layer.start_position(syntax).row, self.layer.start_byte(syntax));
                let mut reference = bare_ref(&owner, name, EdgeKind::References, line, column);
                reference.reference_kind = ReferenceKind::FunctionRef;
                self.dependencies.candidates.push(FnRefCandidate {
                    reference,
                    mode,
                    explicit,
                    skip_gate,
                    container: self.layer.byte_range(node),
                });
            }
        }
    }
}
