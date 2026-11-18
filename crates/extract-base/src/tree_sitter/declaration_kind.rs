//! Ordered declaration classification based on grammar mappings and the current scope.

use super::ExtractorContext;
use ::shared::NodeKind;
use ::tree_sitter::Node;

pub(crate) fn declaration_kind(node: Node, ctx: &ExtractorContext) -> Option<NodeKind> {
    let e = ctx.extractor;
    let kind = node.kind();
    if e.function_types().contains(&kind)
        || (kind == "function_signature" && e.hooks().is_ambient_function(node, ctx.file_path))
    {
        return Some(if ctx.inside_class() && e.method_types().contains(&kind) {
            NodeKind::Method
        } else {
            NodeKind::Function
        });
    }
    if e.class_types().contains(&kind) {
        return Some(e.hooks().classify_class(node));
    }
    if e.options().extra_class_types.contains(&kind) {
        return Some(NodeKind::Class);
    }
    if e.method_types().contains(&kind) {
        return e.hooks().classify_method_in(node, &ctx.walk_source());
    }
    for (types, mapped) in [
        (
            e.interface_types(),
            e.options().interface_kind.unwrap_or(NodeKind::Interface),
        ),
        (e.struct_types(), NodeKind::Struct),
        (e.union_types(), NodeKind::Union),
        (e.enum_types(), NodeKind::Enum),
        (e.enum_member_types(), NodeKind::EnumMember),
        (e.type_alias_types(), NodeKind::TypeAlias),
    ] {
        if types.contains(&kind) {
            return Some(mapped);
        }
    }
    if ctx.inside_class() {
        if e.property_types().contains(&kind) {
            return Some(NodeKind::Property);
        }
        if e.field_types().contains(&kind) {
            return Some(NodeKind::Field);
        }
    }
    None
}
