//! `ReferenceResolver::resolve_function_value`: a `function_ref` keeps the import answer when it targets a function
//! or method (a class too in Python), else the function-ref matcher's; a `this.<member>` name takes
//! `this_member_fn_ref`'s answer and never reaches either.

use super::resolve_function_ref::resolve_function_ref;
use super::resolve_function_ref::this_member_fn_ref::this_member_fn_ref;
use super::ReferenceResolver;
use crate::name_match::gate_language_match;
use ::resolve_base::types::ResolvedRef;
use ::resolve_base::types::UnresolvedRef;
use ::shared::Language;
use ::shared::NodeKind;

impl ReferenceResolver<'_> {
    /// A `this.<member>` `function_ref` takes `this_member_fn_ref`'s answer and nothing else: it never reaches the
    /// import or the function-ref matcher. Any other `function_ref` takes the import answer when it targets a function
    /// or method (a class too in Python), else the function-ref matcher's, which reads the run's import resolver
    /// (`type_imports`) for a JS-family name bound from a package outside the repository.
    pub(super) fn resolve_function_value(&self, r: &UnresolvedRef) -> Option<ResolvedRef> {
        if r.reference_name.starts_with("this.") {
            return gate_language_match(this_member_fn_ref(r, self.ctx), r, self.ctx);
        }
        if let Some(imported) = self.via_import(r) {
            let kind = self
                .ctx
                .get_node_by_id(&imported.target_node_id)
                .map(|n| n.kind);
            let fits = matches!(kind, Some(NodeKind::Function | NodeKind::Method))
                || (r.language == Language::Python && kind == Some(NodeKind::Class));
            if fits {
                return Some(imported);
            }
        }
        gate_language_match(resolve_function_ref(r, self.ctx, &self.go, &self.type_imports), r, self.ctx)
    }
}
