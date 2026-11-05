use super::{GlobState, GlobStep};

#[derive(Clone)]
pub(super) struct GlobBranch<'a> {
    pub(super) state: GlobState,
    pub(super) todo: Vec<GlobStep<'a>>,
}
