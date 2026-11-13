//! `is_dart_constructor`: is a Dart method a named constructor?

use regex::Regex;

use crate::rust::rust_byte_column;
use ::resolve_base::context::file_lines;
use ::resolve_base::context::ResolutionContext;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;

/// Whether the Dart method `n` is a named constructor (fork `isDartConstructor`, `name-matcher.ts:5089-5103`):
/// `Foo.named(…)`, `factory Foo.of(…)`, `const Foo.value(…)`, read from its declaration line at its column. Dart
/// reaches one only through its class, never by a bare name: a parameter `value` passed on is not
/// `const BlocProvider.value(…)`. The fork's `(?![\w$])` after the name is checked by hand (the `regex` crate has no
/// lookahead). `start_column` is read as UTF-16 units, as the fork's string slice does.
pub(crate) fn is_dart_constructor(n: &Node, ctx: &dyn ResolutionContext) -> bool {
    if n.language != Language::Dart || n.kind != NodeKind::Method {
        return false;
    }
    let Some(owner) = n
        .qualified_name
        .rsplit_once("::")
        .and_then(|(path, _)| path.rsplit("::").next())
        .filter(|owner| !owner.is_empty())
    else {
        return false;
    };
    let Some(line) = file_lines(ctx, &n.file_path)
        .zip((n.start_line as usize).checked_sub(1))
        .and_then(|(lines, index)| lines.into_iter().nth(index))
    else {
        return false;
    };
    let head = &line[rust_byte_column(&line, n.start_column)..];
    let Ok(declares) = Regex::new(&format!(
        r"^(?:(?:const|factory|external)\s+)*{}\s*\.\s*{}",
        regex::escape(owner),
        regex::escape(&n.name)
    )) else {
        return false;
    };
    declares.find(head).is_some_and(|m| {
        !head[m.end()..].starts_with(|c: char| c.is_ascii_alphanumeric() || c == '_' || c == '$')
    })
}
