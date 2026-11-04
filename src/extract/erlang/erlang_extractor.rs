//! Erlang hook state belongs to one extraction and is reset even when an adapter is reused for the same path.

use super::ErlangState;
use std::cell::RefCell;

#[derive(Default)]
pub(crate) struct ErlangExtractor {
    pub state: RefCell<ErlangState>,
}
