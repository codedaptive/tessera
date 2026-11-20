//! `extend_receiver`: a receiver with one more field or method-call link, as kernel receiver_chain counts links.

use super::CallReceiver;
use ::extract_base::tree_sitter::{is_word_name, RUST_RECEIVER_CHAIN_MAX_LINKS};

/// `receiver` followed by `.link` (a field, a tuple index such as `0`), or by `.link(..)` when `call`. A chain
/// keeps growing only from an ASCII name or `self` through ASCII-named links, as receiver_chain accepts them;
/// any other step makes the receiver `Other`, except that a metavariable stays one. A chain
/// already `RUST_RECEIVER_CHAIN_MAX_LINKS` links long becomes `Other`, as the kernel stops its chain there.
pub(crate) fn extend_receiver(receiver: CallReceiver, link: &str, call: bool) -> CallReceiver {
    let valid = is_word_name(link)
        || (!call && !link.is_empty() && link.bytes().all(|byte| byte.is_ascii_digit()));
    let written = if call {
        format!("{link}()")
    } else {
        link.to_string()
    };
    match receiver {
        CallReceiver::Root(root) if valid && is_word_name(&root) => CallReceiver::Chain {
            text: format!("{root}.{written}"),
            links: 1,
        },
        CallReceiver::Chain { text, links } if valid && links < RUST_RECEIVER_CHAIN_MAX_LINKS => {
            CallReceiver::Chain {
                text: format!("{text}.{written}"),
                links: links + 1,
            }
        }
        CallReceiver::Metavariable => CallReceiver::Metavariable,
        _ => CallReceiver::Other,
    }
}
