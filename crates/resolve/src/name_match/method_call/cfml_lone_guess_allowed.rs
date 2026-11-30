//! `cfml_lone_guess_allowed`: may a CFML receiver take the one method of a name?

use super::is_sender_receiver::is_sender_receiver;
use super::shares_receiver_word::shares_receiver_word;
use ::shared::Node;

/// Whether the one method of a name, `only`, may be guessed for a CFML or CFScript call on `receiver`, which nothing
/// types (fork name-matcher.ts:25432-25435, its untyped-receiver gate; `UNTYPED_RECEIVER_LANGUAGES`, :31764): the
/// receiver is the sender itself (`is_sender_receiver`) or is named after the method's owner
/// (`shares_receiver_word`). `server.keyExists()` is the struct member function, not the one component method named
/// `keyExists`.
pub(crate) fn cfml_lone_guess_allowed(receiver: &str, only: &Node) -> bool {
    is_sender_receiver(receiver) || shares_receiver_word(receiver, only)
}
