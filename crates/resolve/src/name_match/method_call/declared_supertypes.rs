//! `declared_supertypes`: the supertypes a class declaration names, by name.

use ::resolve_base::cached_regex::cached_regex;
use ::resolve_base::context::file_lines;
use ::resolve_base::context::ResolutionContext;
use crate::name_match::ts_class_head;
use crate::name_match::receiver_type::class_head_supertypes;
use crate::swift::call_shape::swift_decl_of;
use ::shared::Language;
use ::shared::Node;

/// The simple names a class declaration extends or conforms to, read from its source (fork `declaredSupertypes`):
/// for Swift every declaration and extension of the name (`swift_decl_of`, the standard library's and UIKit's own
/// first), for Java, C# and Kotlin the class's head (`class_head_supertypes`), for TS, TSX, JS and JSX the name its
/// head `extends` (fork 4fdda779 name-matcher.ts:23161-23162; `implements` is not read). Pascal's reader is the scope
/// resolver's `driver/pascal/pascal_supertypes`, used by its scope lookups (parenless names and the call gate); this
/// reader names none for Pascal.
/// The fork's Dart, Objective-C, Scala, Python, Ruby and PHP readers come with those languages; until then they name
/// none.
pub(crate) fn declared_supertypes(cls: &Node, ctx: &dyn ResolutionContext) -> Vec<String> {
    match cls.language {
        Language::Swift => swift_decl_of(&cls.name, ctx).0,
        Language::Java | Language::Csharp | Language::Kotlin => class_head_supertypes(cls, ctx),
        Language::Typescript | Language::Tsx | Language::Javascript | Language::Jsx => {
            let lines = file_lines(ctx, &cls.file_path).unwrap_or_default();
            let head = ts_class_head(&lines, cls);
            cached_regex(r"(?-u:\b)extends\s+([A-Za-z0-9_.\\]+)")
                .and_then(|re| re.captures(&head).map(|c| names(&c[1])))
                .unwrap_or_default()
        }
        _ => Vec::new(),
    }
}

/// The names in a supertype list, each by its last segment after `::`, `.` or `\`, without Python's `metaclass` and
/// `object` (fork `names`, name-matcher.ts:23144-23145). `\w` is ASCII, as in JS.
fn names(text: &str) -> Vec<String> {
    let (Some(word), Some(separator)) = (
        cached_regex(r"[A-Za-z_][A-Za-z0-9_.:\\]*"),
        cached_regex(r"::|\.|\\"),
    ) else {
        return Vec::new();
    };
    word.find_iter(text)
        .filter_map(|m| separator.split(m.as_str()).last().map(str::to_string))
        .filter(|w| w != "metaclass" && w != "object")
        .collect()
}
