//! `VbBinding`: what a statement says a local is.

use super::VbType;

/// What a statement says a local is: its type, the call whose result it holds, the collection a `For Each` walks,
/// or a binding that names no type (fork vbnet-receivers.ts:56-61).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum VbBinding {
    Type(VbType),
    Call { receiver: Option<String>, member: String },
    Each { collection: String },
    Unknown,
}
