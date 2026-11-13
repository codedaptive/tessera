//! `java_supertypes_of`: the simple names a Java type's declarations extend or implement.

use super::is_java_type_kind::is_java_type_kind;
use ::resolve_base::context::file_lines;
use ::resolve_base::context::ResolutionContext;
use ::shared::Language;
use regex::Regex;
use std::sync::LazyLock;

// Fork `name-matcher.ts:5034-5036`; JavaScript's ASCII `\b` and `\w` are written as such (Rust's are Unicode).
static CLAUSE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?-u:\b)(?:extends|implements)(?-u:\b)([^{]*)\{")
        .unwrap_or_else(|err| panic!("invalid Java supertype clause regex: {err}"))
});
static GENERICS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"<[^<>]*(?:<[^<>]*>[^<>]*)*>").unwrap_or_else(|err| panic!("invalid Java generics regex: {err}"))
});
static DOTTED_NAME: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"[A-Za-z_$][A-Za-z0-9_$]*(?:\.[A-Za-z_$][A-Za-z0-9_$]*)*")
        .unwrap_or_else(|err| panic!("invalid Java dotted name regex: {err}"))
});

/// The names in the `extends`/`implements … {` clause of `head`: generics removed, each dotted name's last segment,
/// the words `extends` and `implements` skipped (fork `name-matcher.ts:5034-5040`).
fn clause_names(head: &str) -> Vec<String> {
    let clause = CLAUSE.captures(head).and_then(|c| c.get(1)).map_or("", |m| m.as_str());
    let flat = GENERICS.replace_all(clause, "");
    DOTTED_NAME
        .find_iter(&flat)
        .filter_map(|m| m.as_str().rsplit('.').next())
        .filter(|simple| !matches!(*simple, "extends" | "implements"))
        .map(str::to_owned)
        .collect()
}

/// The supertype names of every Java type declaration named `type_name`, in declaration order (fork
/// `javaSupertypesOf`, `name-matcher.ts:5020-5043`): each declaration's clause is read from the six lines starting at
/// its `start_line`, joined by spaces, so a header wrapped over several lines still counts.
pub(crate) fn java_supertypes_of(type_name: &str, ctx: &dyn ResolutionContext) -> Vec<String> {
    ctx.get_nodes_by_name(type_name)
        .into_iter()
        .filter(|decl| decl.language == Language::Java && is_java_type_kind(decl.kind))
        .flat_map(|decl| {
            let skip = usize::try_from(decl.start_line.saturating_sub(1)).unwrap_or(usize::MAX);
            let lines = file_lines(ctx, &decl.file_path).unwrap_or_default();
            clause_names(&lines.iter().skip(skip).take(6).map(String::as_str).collect::<Vec<_>>().join(" "))
        })
        .collect()
}
