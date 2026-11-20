pub(super) struct GlobGroupPrefix {
    pub(super) begin: usize,
    pub(super) capturing: bool,
    pub(super) name: Option<Vec<u16>>,
    pub(super) look: Option<(bool, bool)>,
}
