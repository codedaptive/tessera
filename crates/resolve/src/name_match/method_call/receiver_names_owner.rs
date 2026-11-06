//! `receiver_names_owner`: is a receiver named after a method's owner, the way its language reads it?

use super::shares_receiver_word::shares_receiver_word;
use crate::shared::Node;

/// Whether a receiver is named after `method`'s owner (fork `receiverNamesOwner`): a shared word or the owner's name
/// (`shares_receiver_word`). The fork's Go rule (the owner's name itself) and Dart rule (an extension's `on` type) come
/// with those languages.
pub(crate) fn receiver_names_owner(receiver: &str, method: &Node) -> bool {
    shares_receiver_word(receiver, method)
}
