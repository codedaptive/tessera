//! `own_unit_declaration`: a unit's own declaration of a name, seen from one of its files.

use ::resolve_base::context::ResolutionContext;
use ::shared::Node;

use super::{own_unit_files, unit_declaration, PascalMemo};

/// The first top-level declaration of `lower` in `from_file`'s own unit files (see `own_unit_files`), each read as
/// its own file sees it (the fork's `ownUnitDeclaration`, pascal-scope.ts:859-866).
pub(super) fn own_unit_declaration(from_file: &str, lower: &str, ctx: &dyn ResolutionContext, memo: &PascalMemo) -> Option<Node> {
    own_unit_files(from_file, ctx, memo).iter().find_map(|file| unit_declaration(file, lower, file, ctx, memo))
}
