//! `is_dart_setter`: is a Dart member a setter?

use std::sync::PoisonError;

use super::accessor_tails::accessor_tails;
use crate::name_match::ExactNameMemo;
use crate::rust::rust_byte_column;
use crate::synthesis::js_code_binds_name::is_js_space;
use ::resolve_base::context::ResolutionContext;
use ::shared::{Language, Node, NodeKind};

/// Whether the Dart method `n` is a setter, declared `set <name>(…)`: no call or read runs it (fork `isDartSetter`,
/// `name-matcher.ts:6280-6290`). Read from its declaration line from its column (UTF-16 units, as the fork's string
/// slice counts). Kept in `memo` per node id until `DartMemo::clear`; the file is read through `memo` with the chain
/// memo's lock released.
pub(crate) fn is_dart_setter(n: &Node, ctx: &dyn ResolutionContext, memo: &ExactNameMemo) -> bool {
    if n.language != Language::Dart || n.kind != NodeKind::Method {
        return false;
    }
    if let Some(&known) = memo.dart.chain.lock().unwrap_or_else(PoisonError::into_inner).setters.get(&n.id) {
        return known;
    }
    let file = memo.file(ctx, &n.file_path);
    let line = file
        .as_ref()
        .and_then(|file| (n.start_line as usize).checked_sub(1).and_then(|at| file.lines.get(at)))
        .map_or("", String::as_str);
    let head = &line[rust_byte_column(line, n.start_column)..];
    let setter = accessor_tails(head, "set", &n.name).any(|rest| rest.trim_start_matches(is_js_space).starts_with('('));
    memo.dart.chain.lock().unwrap_or_else(PoisonError::into_inner).setters.insert(n.id.clone(), setter);
    setter
}
