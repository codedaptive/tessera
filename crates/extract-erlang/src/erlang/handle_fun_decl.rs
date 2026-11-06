//! Clause identity includes arity. A continuation extends only endLine, retaining the first clause's endColumn.

use super::{atom_text, collapsed_text, named_arg_count, preceding_spec, ErlangState};
use ::extract_base::tree_sitter::ExtractorContext;
use ::extract_base::tree_sitter::NodeExtra;
use ::shared::NodeKind;
use ::tree_sitter::Node;
use std::cell::RefCell;

pub(crate) fn handle_fun_decl(
    node: Node,
    ctx: &mut ExtractorContext,
    state: &RefCell<ErlangState>,
) {
    let mut cursor = node.walk();
    let clauses: Vec<_> = node
        .named_children(&mut cursor)
        .filter(|n| n.kind() == "function_clause")
        .collect();
    let Some(first) = clauses.first() else {
        return;
    };
    let Some(name_node) = first.child_by_field_name("name") else {
        return;
    };
    let name = atom_text(name_node, ctx.source);
    if name.is_empty() {
        return;
    }
    let arity = named_arg_count(first.child_by_field_name("args"));
    let previous = state
        .borrow()
        .last_function
        .clone()
        .filter(|(n, a, _)| *n == name && *a == arity);
    let index = if let Some((_, _, index)) = previous {
        ctx.result.nodes[index].end_line = ctx.result.nodes[index]
            .end_line
            .max(u32::try_from(node.end_position().row + 1).unwrap_or(u32::MAX));
        index
    } else {
        let spec = preceding_spec(node, &name, arity, ctx.source);
        let signature = spec
            .map(|spec| collapsed_text(&ctx.source[spec.byte_range()], 300))
            .or_else(|| {
                let end = first
                    .child_by_field_name("body")
                    .map_or(first.end_byte(), |b| b.start_byte());
                let header = collapsed_text(&ctx.source[first.start_byte()..end], usize::MAX);
                if header.is_empty() {
                    None
                } else {
                    Some(header)
                }
            });
        let exported = {
            let facts = state.borrow();
            facts.export_all
                || facts.exports.contains(&format!("{name}/{arity}"))
                || facts.exports.contains(&name)
        };
        let extra = NodeExtra {
            docstring: ::kernel::docstring::preceding_docstring(spec.unwrap_or(node), ctx.source),
            signature,
            is_exported: Some(exported),
            ..NodeExtra::default()
        };
        let Some(index) = ctx.create_node(NodeKind::Function, &name, node, extra) else {
            return;
        };
        ctx.result.nodes[index]
            .qualified_name
            .push_str(&format!("/{arity}"));
        state.borrow_mut().last_function = Some((name, arity, index));
        index
    };
    let id = ctx.result.nodes[index].id.clone();
    ctx.push_scope(id.clone());
    for clause in clauses {
        ctx.visit_function_body(clause, &id);
    }
    ctx.pop_scope();
}
