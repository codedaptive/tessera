//! `BuilderToServer`: anything the builder sends.

use serde::{Deserialize, Serialize};

use super::{BuilderPush, BuilderReply};

/// A reply or a push, written as the bare message (the fork's `BuilderToServer` union): a message with an `id` is a
/// reply, one without is a push (the fork's `isReply`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum BuilderToServer {
    Reply(BuilderReply),
    Push(BuilderPush),
}
