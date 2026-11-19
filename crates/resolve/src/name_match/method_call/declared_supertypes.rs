//! `declared_supertypes`: the supertypes a class declaration names, by name.

use ::resolve_base::context::file_lines;
use ::resolve_base::context::ResolutionContext;
use crate::cached_regex::cached_regex;
use crate::name_match::receiver_type::class_head_supertypes;
use crate::swift::call_shape::swift_decl_of;
use ::shared::Language;
use ::shared::Node;

/// The simple names a class declaration extends or conforms to, read from its source (fork `declaredSupertypes`):
/// for Swift every declaration and extension of the name (`swift_decl_of`, the standard library's and UIKit's own
/// first), for Java, C# and Kotlin the class's head (`class_head_supertypes`), for TS, TSX, JS and JSX the name its
/// head `extends` (fork 4fdda779 name-matcher.ts:23161-23162; `implements` is not read). The fork's Dart,
/// Objective-C, Scala, Pascal, Python, Ruby and PHP readers come with those languages; until then they name none.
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

/// A TS/JS class's (or interface's) head, from its `class` keyword to its body, with type parameter lists and type
/// arguments left out: the first `extends` in `class EditorPane<M extends object = object> extends Composite<M>` is a
/// constraint, not the class it extends (fork `tsClassHead`, name-matcher.ts:23174-23189). The head is read from the
/// declaration's line and the seven after it, so decorators above the keyword are skipped and the head may wrap. The
/// keyword is found as `class <name>` or `interface <name>`, else the first `class`, else the text's start; `\b` is
/// ASCII, as in JS, so a name such as `$s` ends at the space after it. A `>` after `=` is an arrow's, not a closing
/// angle.
fn ts_class_head(lines: &[String], cls: &Node) -> String {
    let from = (cls.start_line.max(1) as usize - 1).min(lines.len());
    let to = (cls.start_line as usize + 7).min(lines.len());
    let text = lines[from..to].join(" ");
    let named = format!(
        r"(?-u:\b)(?:class|interface)\s+{}(?-u:\b)",
        ::regex::escape(&cls.name)
    );
    let start = [named.as_str(), r"(?-u:\b)class(?-u:\b)"]
        .into_iter()
        .find_map(|p| cached_regex(p)?.find(&text).map(|m| m.start()))
        .unwrap_or(0);
    let mut head = String::new();
    let mut angles = 0u32;
    let mut prev = None;
    for c in text[start..].chars() {
        match c {
            '<' => angles += 1,
            '>' if angles > 0 && prev != Some('=') => angles -= 1,
            '{' if angles == 0 => break,
            _ if angles == 0 => head.push(c),
            _ => {}
        }
        prev = Some(c);
    }
    head
}
