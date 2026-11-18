//! dartTypeArgumentsReceiver, fork 4fdda779 languages/dart.ts:417-428.

use crate::tree_sitter::dart_prev_named;
use ::tree_sitter::Node;
use crate::tree_sitter::WalkSource;

/// The type a call written with type arguments goes through, `BlocProvider` in `BlocProvider<CounterCubit>.value(…)`,
/// when `selector` is the `<…>` between the type and `.value`. Only a constructor is called that way.
pub(super) fn dart_type_arguments_receiver<'s>(selector: Option<Node>, source: WalkSource<'s>) -> Option<&'s str> {
    let selector = selector.filter(|s| {
        s.kind() == "selector" && s.named_child_count() == 1 && s.named_child(0).is_some_and(|c| c.kind() == "type_arguments")
    })?;
    dart_prev_named(selector).filter(|t| t.kind() == "identifier").map(|t| source.node_text(t))
}
