//! `declared_supertypes`: the supertypes a class declaration names, by name.

use crate::resolve::context::ResolutionContext;
use crate::resolve::name_match::receiver_type::class_head_supertypes;
use crate::resolve::swift::call_shape::swift_decl_of;
use crate::shared::{Language, Node};

/// The simple names a class declaration extends or conforms to, read from its source (fork `declaredSupertypes`):
/// for Swift every declaration and extension of the name (`swift_decl_of`, the standard library's and UIKit's own
/// first), for Java, C# and Kotlin the class's head (`class_head_supertypes`). The fork's Dart, Objective-C, Scala,
/// Pascal, Python, Ruby, PHP and TS/JS readers come with those languages; until then they name none.
pub(crate) fn declared_supertypes(cls: &Node, ctx: &dyn ResolutionContext) -> Vec<String> {
    match cls.language {
        Language::Swift => swift_decl_of(&cls.name, ctx).0,
        Language::Java | Language::Csharp | Language::Kotlin => class_head_supertypes(cls, ctx),
        _ => Vec::new(),
    }
}
