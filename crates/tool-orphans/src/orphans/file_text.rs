//! `file_text`: a file's current text, read once per run.

use super::run_state::RunState;
use std::rc::Rc;

/// The current text of the file at `path`, read through the run's io once; `None` when it cannot be read.
pub(super) fn file_text(st: &mut RunState<'_>, path: &str) -> Option<Rc<str>> {
    let io = st.io;
    st.texts.entry(path.to_string()).or_insert_with(|| io.source(path).map(Rc::from)).clone()
}
