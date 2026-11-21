//! `cpp_type_named`: the C or C++ type declaration a written name names, looked up from given scopes.

use super::cpp_declared::CppDeclared;
use super::cpp_declared_named::cpp_declared_named;
use super::cpp_lookup::CppLookup;
use super::cpp_type_segments::cpp_type_segments;
use super::lookup_segments::lookup_segments;
use ::shared::Node;

/// The declaration `written` names, looked up from `scopes` (innermost first) by `lookup_segments`, for code at
/// `lookup`'s site (fork `classNode` of `cppTypeNamed` with `site.declared`, cpp-supertypes.ts:374-415,
/// cpp-type-aliases.ts:705-720). None: no scope declares it, and lookup goes on. `Some(None)`: it names no
/// particular type (the scope steps stop there with no edge; a `using` step counts it a miss): `written` is not a
/// plain type name, it names a namespace or other kind, it has an alias in the middle (`Alias::Inner`, whose aliased
/// type the fork follows and this port does not), or `declaration_node` cannot tell which of several declarations is
/// meant. Else the class, the enum or the alias the name ends on, not followed to the type it names.
pub(super) fn cpp_type_named(
    written: &str,
    scopes: &[String],
    lookup: &CppLookup,
) -> Option<Option<Node>> {
    let Some((names, _)) = cpp_type_segments(written) else {
        return Some(None);
    };
    let (found, next) = lookup_segments(&names, scopes, lookup);
    let qualified = match found? {
        CppDeclared::Class(qualified) | CppDeclared::Enum(qualified) => qualified,
        CppDeclared::Alias(qualified) if next == names.len() => qualified,
        CppDeclared::Alias(_) | CppDeclared::Other => return Some(None),
    };
    cpp_declared_named(&qualified, lookup.file, lookup.line, lookup.ctx, lookup.visible)
}
