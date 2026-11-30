//! `pascal_named`: the Pascal nodes a name names, whatever their case.

use ::resolve_base::context::ResolutionContext;
use ::shared::Node;

use super::{pascal_name_index, PascalMemo};

/// Every Pascal node whose name lowercased is `lower`, empty when none is (the fork's `pascalNamed`,
/// pascal-scope.ts:677-686), borrowed from the run's name index.
pub(super) fn pascal_named<'m>(lower: &str, ctx: &dyn ResolutionContext, memo: &'m PascalMemo) -> &'m [Node] {
    pascal_name_index(ctx, memo).get(lower).map_or(&[], Vec::as_slice)
}
