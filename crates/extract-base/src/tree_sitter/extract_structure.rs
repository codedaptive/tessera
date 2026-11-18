//! Class, interface, struct, union and enum creation, with bodies walked through the main visitor
//! (f2b04c92 tree-sitter.ts:2694-2740, 2876-3041). Type aliases take `extract_type_alias` instead.

use super::{declarations::{class_expression_head, CLASS_EXPRESSION_LANGUAGES}, extract_name, symbol_metadata, ExtractorContext};
use ::shared::NodeKind;
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    pub(crate) fn extract_structure(&mut self, node: Node, kind: NodeKind) {
        let extractor = self.extractor;
        let body = extractor
            .hooks()
            .resolve_body(node, extractor.body_field())
            .or_else(|| node.child_by_field_name(extractor.body_field()));
        if body.is_none() && skips_bodiless(node, kind, self) {
            return;
        }
        // An unnamed structure is not discarded for its `<anonymous>` name (tree-sitter.ts:2061 refuses only "").
        let name = extract_name(node, self);
        let mut extra = symbol_metadata(node, kind, self);
        // A class expression's name is bound inside the expression alone, so no module exports the class by it,
        // and its head is its signature: a declaration has none (tree-sitter.ts:2707-2719).
        let expression = node.kind() == "class"
            && CLASS_EXPRESSION_LANGUAGES.contains(&extractor.language());
        if expression {
            extra.is_exported = Some(false);
            extra.signature = body.map(|body| class_expression_head(&self.walk_source(), node, body));
        }
        let scoped = (kind != NodeKind::Interface && kind != NodeKind::Enum)
            .then(|| extractor.hooks().class_scope(node, &self.walk_source()))
            .flatten()
            .map(|scope| self.compose_receiver_qualified_name(&scope, &name));
        extra.qualified_name.clone_from(&scoped);
        let Some(index) = self.create_node(kind, &name, node, extra) else {
            return;
        };
        let id = self.result.nodes[index].id.clone();
        if let Some(scoped) = scoped {
            self.object_path_owners.insert(id.clone(), scoped);
        }
        if !matches!(kind, NodeKind::Interface | NodeKind::Enum) {
            self.open_cpp_body_scope(index, body);
        }
        let entry = self.node_stack.clone();
        self.push_scope(id.clone());
        self.extract_inheritance(node);
        // The class and aggregate paths read member types (tree-sitter.ts:2776, 3017); enums do not.
        if !matches!(kind, NodeKind::Interface | NodeKind::Enum) {
            self.extract_c_member_type_refs(node, index);
        }
        if matches!(kind, NodeKind::Class | NodeKind::Trait | NodeKind::Module | NodeKind::Struct | NodeKind::Union) {
            self.extract_csharp_primary_ctor_param_refs(node, &id);
        }
        // Only the class path decorates (tree-sitter.ts:2733-2736); a class-typed node classified as a struct,
        // enum or interface takes that kind's path, which records no decorators.
        let class_path = extractor.class_types().contains(&node.kind())
            || extractor.options().extra_class_types.contains(&node.kind());
        let class_like = matches!(kind, NodeKind::Class | NodeKind::Trait | NodeKind::Module);
        if class_path && class_like {
            self.extract_decorators(node, index);
        }
        match (kind, body) {
            (NodeKind::Enum, Some(body)) => self.walk_enum_body(body),
            // A bodiless positional record has no members to visit.
            (NodeKind::Struct | NodeKind::Union, None) => {}
            _ => self.visit_named_children(body.unwrap_or(node)),
        }
        if class_like {
            extractor.hooks().synthesize_members(node, self);
        }
        self.node_stack = entry;
    }
}

/// A bodiless declaration that is not a definition: an enum always, a struct or union unless it is a C#
/// positional record or the language allows bodiless structs, a class where the language opts in.
fn skips_bodiless(node: Node, kind: NodeKind, ctx: &ExtractorContext) -> bool {
    let options = ctx.extractor.options();
    match kind {
        NodeKind::Class | NodeKind::Trait | NodeKind::Module => options.skip_bodiless_class,
        NodeKind::Struct | NodeKind::Union => {
            node.kind() != "record_declaration" && !options.allow_bodiless_struct
        }
        NodeKind::Enum => true,
        _ => false,
    }
}
