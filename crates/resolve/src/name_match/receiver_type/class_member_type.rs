//! `class_member_type`: the type a class declares one of its members with.

use regex::Regex;
use std::sync::Arc;

use super::class_member_lines::class_member_lines;
use super::normalize_inferred_type_name::normalize_inferred_type_name;
use ::resolve_base::cached_regex::cached_regex;
use ::resolve_base::context::ResolutionContext;
use ::shared::Language;
use ::shared::Node;

/// A type's optional type arguments and array ranks (fork `TYPE_ARGS`).
const TYPE_ARGS: &str = r"(?:<[^;=(){}<>]*(?:<[^;=(){}<>]*>[^;=(){}<>]*)*>)?\s*(?:\[[\s,]*\]\s*)*";

/// Words that can stand where a declaration's type does without being one (fork `MEMBER_TYPE_NON_TYPES`).
const NON_TYPES: [&str; 48] = [
    "return",
    "new",
    "case",
    "throw",
    "else",
    "in",
    "out",
    "ref",
    "params",
    "await",
    "yield",
    "is",
    "as",
    "using",
    "var",
    "val",
    "goto",
    "nameof",
    "typeof",
    "sizeof",
    "default",
    "when",
    "where",
    "get",
    "set",
    "init",
    "class",
    "interface",
    "enum",
    "struct",
    "record",
    "object",
    "namespace",
    "package",
    "import",
    "extends",
    "implements",
    "fun",
    "static",
    "final",
    "abstract",
    "sealed",
    "override",
    "virtual",
    "delegate",
    "event",
    "permits",
    "throws",
];

/// The pattern of a member declaration of `name`: Kotlin and Swift write `val|var|let name: Type`; the other
/// languages `Type name` followed by `=`, `;`, `,`, `)` or `{`.
fn declaration(language: Language, name: &str) -> Option<Arc<Regex>> {
    let r = regex::escape(name);
    let pattern = match language {
        Language::Kotlin | Language::Swift => {
            format!(r"(?-u:\b)(?:val|var|let)\s+{r}\s*:\s*([A-Z][A-Za-z0-9_.]*)")
        }
        _ => format!(
            r"(?:^|[\s(,])([A-Za-z_][A-Za-z0-9_.]*)\s*{TYPE_ARGS}\??\s+{r}\s*(?:[=;,)]|\{{)"
        ),
    };
    cached_regex(&pattern)
}

/// The type `cls` declares a member `name` with, read from its own member lines (`class_member_lines`), normalized
/// (fork `classMemberType`): the first line that declares it. A match inside parentheses at body depth is a method's
/// parameter, not a member; only the header's (a primary constructor's) parentheses declare members. `None` when the
/// class declares no such member. The pattern needs `name` literally, so it is built on the first member line that
/// holds `name`; one that does not compile answers `None`.
pub(crate) fn class_member_type(
    cls: &Node,
    name: &str,
    ctx: &dyn ResolutionContext,
) -> Option<String> {
    let mut pattern = None;
    for (text, depth) in class_member_lines(cls, ctx) {
        if !text.contains(name) {
            continue;
        }
        let pattern = pattern.get_or_insert_with(|| declaration(cls.language, name)).as_ref()?;
        let Some(c) = pattern.captures(&text) else {
            continue;
        };
        let start = c.get(0).map_or(0, |m| m.start());
        let before = &text[..start];
        let in_parens = depth == 1 && before.matches('(').count() > before.matches(')').count();
        if !in_parens && !NON_TYPES.contains(&&c[1]) {
            return normalize_inferred_type_name(&c[1]);
        }
    }
    None
}
