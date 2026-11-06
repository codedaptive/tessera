//! `compose_qualified_name`: the fork's `composeQualifiedName`.

/// The qualified name of a method written `receiver::name` inside the namespaces `prefix` (outermost first, each as
/// written), as the walker composes an out-of-line definition's: the receiver is anchored at the first namespace
/// its first segment re-spells, the namespaces from there on dropped.
pub(crate) fn compose_qualified_name(prefix: &[String], receiver: &str, name: &str) -> String {
    let base = format!("{receiver}::{name}");
    let first = receiver.split("::").next().unwrap_or(receiver);
    let kept = match prefix.iter().position(|p| p == first) {
        Some(anchor) => &prefix[..anchor],
        None => prefix,
    };
    if kept.is_empty() {
        base
    } else {
        format!("{}::{base}", kept.join("::"))
    }
}
