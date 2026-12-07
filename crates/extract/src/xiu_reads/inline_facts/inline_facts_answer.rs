//! The `InlineFactsAnswer` enum: what `inline_facts` says about one function.
//! No sibling test file: it is data with derived traits only, with no behaviour of its own a test could fail on.

use super::{InlineBody, InlineReason};

/// What `inline_facts` says about one function.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InlineFactsAnswer {
    /// The function's facts.
    Facts {
        /// Every one of SPEC rule 64's reasons 1 to 4 and 6 that applies, in the contract's order; empty when the
        /// function is inlinable.
        reasons: Vec<InlineReason>,
        /// `Some` exactly when `NotSingleStatement` is not in `reasons`.
        body: Option<InlineBody>,
    },
    /// The position names no function with a body.
    NoFunction,
    /// The language is neither Rust nor Python.
    Unsupported,
}
