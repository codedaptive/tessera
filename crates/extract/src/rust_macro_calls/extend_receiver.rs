//! `extend_receiver`: a receiver with one more field or method-call link, as kernel receiver_chain counts links.

use super::CallReceiver;

/// The most links a receiver chain keeps (kernel/src/rustlang.rs RECEIVER_CHAIN_MAX_LINKS); past it the kernel
/// names a method by its bare name.
const RECEIVER_CHAIN_MAX_LINKS: usize = 16;

/// `receiver` followed by `.link` (a field, a tuple index such as `0`), or by `.link(..)` when `call`. A chain
/// keeps growing only from an ASCII name or `self` through ASCII-named links, as receiver_chain accepts them;
/// any other step makes the receiver `Other`, except that a metavariable stays one.
pub(crate) fn extend_receiver(receiver: CallReceiver, link: &str, call: bool) -> CallReceiver {
    let valid = is_rust_ident(link)
        || (!call && !link.is_empty() && link.bytes().all(|byte| byte.is_ascii_digit()));
    let written = if call {
        format!("{link}()")
    } else {
        link.to_string()
    };
    match receiver {
        CallReceiver::Root(root) if valid && is_rust_ident(&root) => CallReceiver::Chain {
            text: format!("{root}.{written}"),
            links: 1,
        },
        CallReceiver::Chain { text, links } if valid && links < RECEIVER_CHAIN_MAX_LINKS => {
            CallReceiver::Chain {
                text: format!("{text}.{written}"),
                links: links + 1,
            }
        }
        CallReceiver::Metavariable => CallReceiver::Metavariable,
        _ => CallReceiver::Other,
    }
}

/// kernel is_rust_ident: an ASCII letter or `_`, then ASCII letters, digits or `_`.
fn is_rust_ident(text: &str) -> bool {
    let mut bytes = text.bytes();
    bytes
        .next()
        .is_some_and(|first| first.is_ascii_alphabetic() || first == b'_')
        && bytes.all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
}
