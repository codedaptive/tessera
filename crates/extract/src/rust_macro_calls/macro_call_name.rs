//! `macro_call_name`: the name the kernel gives a method call, from its receiver.

use super::CallReceiver;

/// The name of `.method(..)` called on `receiver`, as kernel/src/rustlang.rs extract_call writes it: `x.m`,
/// `self.m`, `x.a.b().m`, `Foo::new().m`, else the bare `m`. `None` on a literal, where the kernel emits no call,
/// and on a metavariable, whose receiver is unknown until expansion.
pub(crate) fn macro_call_name(receiver: &CallReceiver, method: &str) -> Option<String> {
    match receiver {
        // The kernel keeps no receiver named like another language's `self` (`this`, `cls`) on a plain name.
        CallReceiver::Root(root) if matches!(root.as_str(), "this" | "cls") => {
            Some(method.to_string())
        }
        CallReceiver::Root(text) | CallReceiver::Chain { text, .. } => {
            Some(format!("{text}.{method}"))
        }
        CallReceiver::PathCall(path) => Some(format!("{path}().{method}")),
        CallReceiver::Other => Some(method.to_string()),
        CallReceiver::Literal | CallReceiver::Metavariable => None,
    }
}
