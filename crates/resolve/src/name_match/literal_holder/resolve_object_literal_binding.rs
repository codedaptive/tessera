//! `resolve_object_literal_binding`: `container.member` through the binding an object literal's property names (fork
//! name-matcher.ts:15571).

use super::js_block_index::JsBlockIndex;
use super::object_literal_property::object_literal_property;
use super::range_within::range_within;
use crate::js::is_js_word_char;
use crate::rust::rust_byte_column;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::driver::ImportStrategy;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::types::{ResolvedBy, ResolvedRef, UnresolvedRef};
use ::shared::{EdgeKind, Node, NodeKind, ReferenceKind};
use ::strip_comments::strip_comments::{blank_string_contents, strip_comments_for_regex, CommentLang};

/// The confidence and strategy of a member reached through its binding (fork name-matcher.ts:15618, :15624).
const CONFIDENCE: f64 = 0.85;

/// Whether `name` stands at `at` in `text` as a whole word: no `[\w$]` on either side.
fn is_word_at(text: &str, at: usize, name: &str) -> bool {
    !text[..at].ends_with(is_js_word_char) && !text[at + name.len()..].starts_with(is_js_word_char)
}

/// Whether the text before a `(` ends with a control-flow word, `if`, `while`, `for`, `switch` or `with`, on a word
/// boundary (fork name-matcher.ts:31725, `\b(?:if|while|for|switch|with)\s*$`).
fn ends_with_control_word(before: &str) -> bool {
    let before = before.trim_end();
    ["if", "while", "for", "switch", "with"].iter().any(|word| {
        before
            .strip_suffix(word)
            .is_some_and(|rest| !rest.ends_with(|c: char| c.is_ascii_alphanumeric() || c == '_'))
    })
}

/// Whether a parameter list's close is followed by a body: `=>` or `{`, after an optional `: Type` (fork
/// name-matcher.ts:31732, `^\s*(?::[^=;{]*)?(?:=>|\{)`).
fn opens_body(after: &str) -> bool {
    let rest = after.trim_start();
    let rest = rest.strip_prefix(':').map_or(rest, |typed| &typed[typed.find(['=', ';', '{']).unwrap_or(typed.len())..]);
    rest.starts_with("=>") || rest.starts_with('{')
}

/// Whether `code` takes `name` as a parameter (fork `hasParameterBinding`, name-matcher.ts:31721-31735): a bare
/// `name =>`, or a balanced `(…)` that is no control-flow head's, names `name` as a whole word, and opens a body.
fn has_parameter_binding(code: &str, name: &str) -> bool {
    let arrow = code.match_indices(name).any(|(at, _)| {
        !code[..at].ends_with(is_js_word_char) && code[at + name.len()..].trim_start().starts_with("=>")
    });
    if arrow {
        return true;
    }
    let bytes = code.as_bytes();
    (0..bytes.len()).filter(|&i| bytes[i] == b'(').any(|i| {
        if ends_with_control_word(&code[..i]) {
            return false;
        }
        let mut depth = 1;
        let mut j = i + 1;
        while j < bytes.len() && depth > 0 {
            match bytes[j] {
                b'(' => depth += 1,
                b')' => depth -= 1,
                _ => {}
            }
            j += 1;
        }
        if depth != 0 {
            return false;
        }
        let list = &code[i + 1..j - 1];
        list.match_indices(name).any(|(at, _)| is_word_at(list, at, name)) && opens_body(&code[j..])
    })
}

/// The offsets of the `{` of every block open at a node's start in `code`, outermost first (the fork's `scopeAt`,
/// name-matcher.ts:15591-15599). Columns are read as UTF-16 units on the node's line.
fn scope_at(n: &Node, lines: &[String], index: &JsBlockIndex) -> Vec<usize> {
    let line = usize::try_from(n.start_line).unwrap_or(usize::MAX);
    let text = line.checked_sub(1).and_then(|at| lines.get(at)).map_or("", String::as_str);
    let mut scope = Vec::new();
    let mut at = index.offset(line, rust_byte_column(text, n.start_column));
    while let Some((open, _)) = index.block_at(at) {
        scope.push(open);
        at = open;
    }
    scope.reverse();
    scope
}

/// `container.member` where the member's property names a binding, `{ getUser }` or `{ getUser: fetchUser }` (fork
/// `resolveObjectLiteralBinding`, name-matcher.ts:15571-15627): that binding where the literal is written. `None`
/// when a function or method around the container takes the binding as a parameter (its signature read as
/// `hasParameterBinding` reads it). Otherwise the nearest of the container's file's functions, classes, constants,
/// variables and components named the binding whose blocks hold the container: it is the answer when the reference
/// accepts it (a call takes a function, method or class; another reference also a constant, variable or component),
/// and none when it does not, as a nearer value shadows an outer function. With no such local, the binding through
/// the container file's imports (`ImportStrategy::resolve_via_import`, the fork's `resolveImport`, asked from the
/// container's position), when the reference accepts what it reaches. Both answer at 0.85, instance-method.
pub(crate) fn resolve_object_literal_binding(
    container: &Node,
    member: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    imports: &JsImportResolver,
) -> Option<ResolvedRef> {
    let binding = object_literal_property(container, member, ctx).flatten().and_then(|(binding, _)| binding)?;
    let in_file = ctx.get_nodes_in_file(&container.file_path);
    let shadowed = in_file.iter().any(|n| {
        matches!(n.kind, NodeKind::Function | NodeKind::Method)
            && range_within(container, n)
            && n.signature.as_deref().is_some_and(|s| has_parameter_binding(&format!("{s} {{"), &binding))
    });
    if shadowed {
        return None;
    }
    let lines = ctx.read_lines(&container.file_path)?;
    let index = JsBlockIndex::read(&blank_string_contents(
        &strip_comments_for_regex(&lines.join("\n"), CommentLang::TypeScript),
        None,
    ));
    let scope = scope_at(container, &lines, &index);
    let is_call = r.reference_kind == ReferenceKind::Edge(EdgeKind::Calls);
    let accepts = |n: &Node| match n.kind {
        NodeKind::Function | NodeKind::Method | NodeKind::Class => true,
        NodeKind::Constant | NodeKind::Variable | NodeKind::Component => !is_call,
        _ => false,
    };
    let mut nearest: Option<(usize, &Node)> = None;
    for n in in_file.iter().filter(|n| {
        n.name == binding
            && n.id != container.id
            && matches!(
                n.kind,
                NodeKind::Function | NodeKind::Class | NodeKind::Constant | NodeKind::Variable | NodeKind::Component
            )
    }) {
        let own = scope_at(n, &lines, &index);
        if scope.starts_with(&own) && nearest.is_none_or(|(depth, _)| own.len() > depth) {
            nearest = Some((own.len(), n));
        }
    }
    if let Some((_, local)) = nearest {
        return accepts(local).then(|| ResolvedRef::new(r, &local.id, CONFIDENCE, ResolvedBy::InstanceMethod));
    }
    let mut at = r.clone();
    (at.file_path, at.language, at.from_node_id) = (container.file_path.clone(), container.language, container.id.clone());
    (at.line, at.column, at.reference_name) = (container.start_line, container.start_column, binding);
    let target = ImportStrategy::resolve_via_import(imports, &at, ctx)
        .and_then(|imported| ctx.get_node_by_id(&imported.target_node_id))
        .filter(accepts)?;
    Some(ResolvedRef::new(r, &target.id, CONFIDENCE, ResolvedBy::InstanceMethod))
}
