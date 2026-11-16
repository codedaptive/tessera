//! The fork's `isCfIncludeCall` (cfscript.ts): `cfinclude(…)`, the function form of `include` and `<cfinclude>`
//! (ACF 11+, Lucee), includes a template rather than calling anything (#2651).

use ::tree_sitter::Node;

/// Whether `node`'s `function` is the identifier `cfinclude`, in any case.
pub(crate) fn is_cf_include_call(node: Node, source: &str) -> bool {
    node.child_by_field_name("function")
        .is_some_and(|f| f.kind() == "identifier" && source[f.byte_range()].eq_ignore_ascii_case("cfinclude"))
}
