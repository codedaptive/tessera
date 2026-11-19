#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(super) struct GlobState {
    pub(super) position: usize,
    pub(super) captures: Vec<Option<(usize, usize)>>,
}
