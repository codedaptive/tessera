//! Callable, class-like and alias rungs of the declaration ladder, in source priority
//! (f2b04c92 tree-sitter.ts:1666-1775).

use super::CLASS_EXPRESSION_LANGUAGES;
use crate::tree_sitter::DispatchOutcome;
use crate::tree_sitter::ExtractorContext;
use crate::tree_sitter::MemberForm;
use ::shared::NodeKind;
use ::tree_sitter::Node;

/// Bodiless signatures that only count as methods where a type declares them (tree-sitter.ts:75).
const SIGNATURE_METHOD_NODE_TYPES: [&str; 2] = ["method_signature", "abstract_method_signature"];

impl ExtractorContext<'_> {
    /// `None` when no callable, class-like or alias rung claims `node`.
    pub(crate) fn dispatch_type_declaration(&mut self, node: Node) -> Option<DispatchOutcome> {
        let e = self.extractor;
        let kind = node.kind();
        if e.function_types().contains(&kind) {
            let callable = if self.inside_class() && e.method_types().contains(&kind) {
                NodeKind::Method
            } else {
                NodeKind::Function
            };
            self.extract_callable(node, callable, None);
            return Some(DispatchOutcome::Stop);
        }
        if kind == "function_signature" && e.hooks().is_ambient_function(node, self.file_path) {
            self.extract_callable(node, NodeKind::Function, None);
            return Some(DispatchOutcome::Stop);
        }
        let anonymous_expression = kind == "class"
            && CLASS_EXPRESSION_LANGUAGES.contains(&e.language())
            && node.child_by_field_name("name").is_none();
        if e.class_types().contains(&kind) && !anonymous_expression {
            self.extract_structure(node, e.hooks().classify_class(node));
            return Some(DispatchOutcome::Stop);
        }
        if e.options().extra_class_types.contains(&kind) {
            self.extract_structure(node, NodeKind::Class);
            return Some(DispatchOutcome::Stop);
        }
        if e.method_types().contains(&kind) && self.signature_counts_as_method(kind) {
            return Some(match e.hooks().classify_method(node) {
                // Not a method: data-member initializers still walk under the enclosing class.
                None => DispatchOutcome::ContinueChildren,
                Some(NodeKind::Property) => self.extract_data_member(node, MemberForm::MethodClassifiedProperty),
                Some(_) => {
                    self.extract_callable(node, NodeKind::Method, None);
                    DispatchOutcome::Stop
                }
            });
        }
        let aggregate = [
            (e.interface_types(), e.options().interface_kind.unwrap_or(NodeKind::Interface)),
            (e.struct_types(), NodeKind::Struct),
            (e.union_types(), NodeKind::Union),
            (e.enum_types(), NodeKind::Enum),
        ]
        .into_iter()
        .find_map(|(types, mapped)| types.contains(&kind).then_some(mapped));
        if let Some(mapped) = aggregate {
            self.extract_structure(node, mapped);
            return Some(DispatchOutcome::Stop);
        }
        if e.type_alias_types().contains(&kind) {
            return Some(if self.extract_type_alias(node) {
                DispatchOutcome::Stop
            } else {
                DispatchOutcome::ContinueChildren
            });
        }
        None
    }

    /// A TS/JS or ArkTS bodiless signature outside a type would mint a phantom method.
    fn signature_counts_as_method(&self, kind: &str) -> bool {
        let ts_family = CLASS_EXPRESSION_LANGUAGES.contains(&self.extractor.language());
        !ts_family || !SIGNATURE_METHOD_NODE_TYPES.contains(&kind) || self.inside_class()
    }
}
