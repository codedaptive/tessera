//! `is_kotlin_extension_in_scope`: can the calling file see a Kotlin method found by name?

use ::resolve_base::context::ResolutionContext;
use ::resolve_base::types::UnresolvedRef;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;
use std::collections::HashSet;

/// Packages every Kotlin file imports without writing it (fork `KOTLIN_DEFAULT_IMPORTS`, name-matcher.ts:9111-9114).
const KOTLIN_DEFAULT_IMPORTS: [&str; 11] = [
    "kotlin",
    "kotlin.annotation",
    "kotlin.collections",
    "kotlin.comparisons",
    "kotlin.io",
    "kotlin.ranges",
    "kotlin.sequences",
    "kotlin.text",
    "kotlin.jvm",
    "java.lang",
    "kotlin.js",
];

/// The kinds whose span puts a declaration inside something, so it is no top-level one (fork
/// `KOTLIN_ENCLOSING_KINDS`, :9115-9117).
const KOTLIN_ENCLOSING_KINDS: [NodeKind; 10] = [
    NodeKind::Class,
    NodeKind::Interface,
    NodeKind::Enum,
    NodeKind::Struct,
    NodeKind::Trait,
    NodeKind::Protocol,
    NodeKind::Module,
    NodeKind::Namespace,
    NodeKind::Function,
    NodeKind::Method,
];

/// A Kotlin file's `package` and what its `import`s bring in: whole names, and the packages of star imports.
#[derive(Default)]
struct KotlinFileScope {
    pkg: String,
    imports: HashSet<String>,
    stars: HashSet<String>,
}

/// Whether a Kotlin method found by its type's name can be called from the reference's file (fork
/// `isKotlinExtensionInScope`, name-matcher.ts:9167-9172): any node that is not a Kotlin method, or is in the calling
/// file, can; so can a member of a class in its file's package (its qualified name starts `<package>::`). An
/// extension, `fun Modes.hidden()` indexed as `Modes::hidden`, is top-level, so only from its own package or through
/// an import of it or its package (`is_kotlin_top_level_visible`).
pub(crate) fn is_kotlin_extension_in_scope(n: &Node, r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> bool {
    if n.language != Language::Kotlin || n.kind != NodeKind::Method || n.file_path == r.file_path {
        return true;
    }
    let pkg = kotlin_file_scope(&n.file_path, ctx).pkg;
    if !pkg.is_empty() && n.qualified_name.starts_with(&format!("{pkg}::")) {
        return true;
    }
    is_kotlin_top_level_visible(n, &pkg, r, ctx)
}

/// Whether a Kotlin method of another file, in package `pkg`, can be named from the call's file as a top-level
/// declaration (fork `isKotlinTopLevelVisible`, :9147-9158, whose language and same-file checks the one caller has
/// made): one inside a node of an enclosing kind (a span holding its own and larger at one end) is not judged and can;
/// else its package must be the calling file's, a star import of it, an import of `<package>.<name>`, or a default
/// import.
fn is_kotlin_top_level_visible(n: &Node, pkg: &str, r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> bool {
    let enclosed = ctx.get_nodes_in_file(&n.file_path).iter().any(|o| {
        o.id != n.id
            && KOTLIN_ENCLOSING_KINDS.contains(&o.kind)
            && o.start_line <= n.start_line
            && o.end_line >= n.end_line
            && (o.start_line < n.start_line || o.end_line > n.end_line)
    });
    if enclosed {
        return true;
    }
    let here = kotlin_file_scope(&r.file_path, ctx);
    let named = if pkg.is_empty() { n.name.clone() } else { format!("{pkg}.{}", n.name) };
    pkg == here.pkg || here.stars.contains(pkg) || here.imports.contains(&named) || KOTLIN_DEFAULT_IMPORTS.contains(&pkg)
}

/// The file's scope (fork `kotlinFileScope`, :9120-9136), read from its text with block comments turned to a space
/// and backticks dropped: the first `package` line's name, and each `import a.b.C` (`as` alias and `;` allowed, a
/// trailing `//` comment too) or `import a.b.*`. An unreadable file has an empty scope.
fn kotlin_file_scope(file: &str, ctx: &dyn ResolutionContext) -> KotlinFileScope {
    let text = drop_block_comments(&ctx.read_file(file).unwrap_or_default()).replace('`', "");
    let mut scope = KotlinFileScope { pkg: package_of(&text).unwrap_or_default(), ..KotlinFileScope::default() };
    for (path, star) in text.split('\n').filter_map(import_of) {
        let into = if star { &mut scope.stars } else { &mut scope.imports };
        into.insert(path.to_string());
    }
    scope
}

/// Each closed `/* … */` replaced by one space; an unclosed `/*` is left as written.
fn drop_block_comments(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(open) = rest.find("/*") {
        let Some(close) = rest[open + 2..].find("*/") else { break };
        out.push_str(&rest[..open]);
        out.push(' ');
        rest = &rest[open + 2 + close + 2..];
    }
    out.push_str(rest);
    out
}

fn is_word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// The leading run of word characters and dots, and what follows it.
fn dotted_run(s: &str) -> (&str, &str) {
    let end = s.find(|c: char| !(is_word(c) || c == '.')).unwrap_or(s.len());
    s.split_at(end)
}

/// The fork's `/^\s*package\s+([\w.]+)/m`: the first line start from which, past any whitespace, `package`, more
/// whitespace and a dotted name follow.
fn package_of(text: &str) -> Option<String> {
    std::iter::once(0).chain(text.match_indices('\n').map(|(i, _)| i + 1)).find_map(|at| {
        let after = text[at..].trim_start().strip_prefix("package")?;
        let name = after.trim_start();
        let (run, _) = dotted_run(name);
        (name.len() < after.len() && !run.is_empty()).then(|| run.to_string())
    })
}

/// The fork's `/^\s*import\s+([\w.]+?)(\.\*)?(?:\s+as\s+\w+)?\s*;?\s*(?:\/\/.*)?$/m` on one line: the imported path
/// and whether it was a star import.
fn import_of(line: &str) -> Option<(&str, bool)> {
    let after = line.trim_start().strip_prefix("import")?;
    let body = after.trim_start();
    if body.len() == after.len() {
        return None;
    }
    let (run, rest) = dotted_run(body);
    let (path, star, rest) = match (rest.strip_prefix('*'), run.strip_suffix('.')) {
        (Some(rest), Some(path)) if !path.is_empty() => (path, true, rest),
        _ => (run, false, rest),
    };
    (!path.is_empty() && is_import_tail(rest)).then_some((path, star))
}

/// What may follow an import's path: an optional `as Alias` after whitespace, whitespace, an optional `;`,
/// whitespace and an optional `//` comment, to the line's end.
fn is_import_tail(rest: &str) -> bool {
    let trimmed = rest.trim_start();
    let rest = match trimmed.strip_prefix("as") {
        Some(alias) if trimmed.len() < rest.len() && alias.trim_start().len() < alias.len() => {
            let name = alias.trim_start();
            let end = name.find(|c: char| !is_word(c)).unwrap_or(name.len());
            if end == 0 {
                return false;
            }
            &name[end..]
        }
        _ => rest,
    };
    let rest = rest.trim_start();
    let rest = rest.strip_prefix(';').unwrap_or(rest).trim_start();
    rest.is_empty() || rest.starts_with("//")
}
