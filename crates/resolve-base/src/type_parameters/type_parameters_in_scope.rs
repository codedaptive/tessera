//! `type_parameters_in_scope`: the type parameters visible at a declaration.

use std::collections::BTreeSet;

use super::declared_type_parameters::declared_type_parameters;
use super::enclosing_declarations::enclosing_declarations;
use super::type_parameter_memo::TypeParameterMemo;
use crate::resolve::context::ResolutionContext;
use crate::shared::Node;

/// The type parameters in scope at `node`: its own and those of the declarations around it, a method's
/// (`<T> T map(Class<T> type)`), its class's (`interface Repository<T>`), an enclosing class's.
pub fn type_parameters_in_scope(
    node: &Node,
    ctx: &dyn ResolutionContext,
    memo: &TypeParameterMemo,
) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    for declaration in enclosing_declarations(&node.file_path, node.start_line, ctx) {
        names.extend(
            declared_type_parameters(&declaration, ctx, memo)
                .keys()
                .cloned(),
        );
    }
    names
}
