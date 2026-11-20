use super::GlobNode;

#[derive(Debug)]
pub(crate) struct CargoGlob {
    pub(super) pattern: String,
    pub(super) node: GlobNode,
    pub(super) captures: usize,
    pub(super) negated: bool,
}
