//! `OneStateAnswer`: what a tool's read in one state of the index gives, before its footer is added.
//! No sibling test: a plain type. `one_state_text_tests.rs` proves how each arm is answered.

use ::server_core::protocol::ToolResult;
use ::shared::FileRecord;

use crate::completeness::Completeness;

/// The outcome of one try of a tool's read (`answer_in_one_state`): a finished answer, or a failure that ends the
/// call with no footer.
pub enum OneStateAnswer {
    /// The call's answer when its read failed (a store error, `tool_failure`): returned as it is.
    Failed(ToolResult),
    /// The answer's parts. `body` of a text answer may be cut to fit its bound, never one of a JSON answer; `tail`
    /// (its notes) is kept whole after it. `completeness` is `None` for an answer rule 45 does not name
    /// (callees): it gets a completeness only from an incomplete index (`state_completeness`). `used` holds the index records of the files the answer used, for the stale test and, where the tool notes them (`noting_files`, or search's read through `answer_noting_in_one_state`), the files the tokens-saved baseline starts from.
    Answer {
        body: String,
        tail: String,
        completeness: Option<Completeness>,
        used: Vec<FileRecord>,
    },
}
