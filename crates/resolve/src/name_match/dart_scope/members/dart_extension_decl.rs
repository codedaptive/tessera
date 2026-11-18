//! `dart_extension_decl`: the Dart `extension` a class node stands for.

use std::sync::LazyLock;

use regex::Regex;

use crate::name_match::ExactNameMemo;
use ::resolve_base::context::ResolutionContext;
use ::shared::{Language, Node, NodeKind};

/// How many lines past its first the head is read (fork `name-matcher.ts:6906`, `n.startLine + 5`): room for the
/// annotations a declaration starts with.
const HEAD_LINES: u32 = 5;

/// The annotations (`@internal`, `@Foo(…)` with one level of nested parentheses) and `//` comments a head starts
/// with (fork `name-matcher.ts:6907`).
static LEADING: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(r"^\s*(?:(?:@[A-Za-z0-9_$.]+(?:\s*\((?:[^()]|\([^()]*\))*\))?|//[^\n]*)\s*)*").ok()
});
/// The `extension` keyword (fork `:6908`); an `extension type` is no extension.
static EXTENSION: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"^extension(?-u:\b)").ok());
static EXTENSION_TYPE: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"^extension\s+type(?-u:\b)").ok());
/// `extension on X`, or `extension<…> on X` with type parameters nested up to three deep: no name (fork `:6912`).
static UNNAMED: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(r"^extension\s*(?:<(?:[^<>]|<(?:[^<>]|<[^<>]*>)*>)*>)?\s*on(?-u:\b)").ok()
});

/// The Dart `extension` declaration the class node `n` stands for, read from its head past the annotations and `//`
/// comments it starts with (riverpod's `@internal extension ContainerReadElement on ProviderContainer`):
/// `Some(named)`, `named` false for `extension on X` and for a generic `extension<T> on X`, which has no name either;
/// `None` for any other declaration, an `extension type` included, or an unreadable file (fork `dartExtensionDecl`,
/// `name-matcher.ts:6903-6913`). The file is read through `memo`.
pub(crate) fn dart_extension_decl(n: &Node, ctx: &dyn ResolutionContext, memo: &ExactNameMemo) -> Option<bool> {
    if n.language != Language::Dart || n.kind != NodeKind::Class {
        return None;
    }
    let (leading, extension, extension_type, unnamed) =
        (LEADING.as_ref()?, EXTENSION.as_ref()?, EXTENSION_TYPE.as_ref()?, UNNAMED.as_ref()?);
    let file = memo.file(ctx, &n.file_path)?;
    let from = (n.start_line.saturating_sub(1) as usize).min(file.lines.len());
    let to = (n.end_line.min(n.start_line.saturating_add(HEAD_LINES)) as usize).clamp(from, file.lines.len());
    let text = file.lines[from..to].join("\n");
    let head = leading.find(&text).map_or(text.as_str(), |m| &text[m.end()..]);
    if !extension.is_match(head) || extension_type.is_match(head) {
        return None;
    }
    Some(!unnamed.is_match(head))
}
