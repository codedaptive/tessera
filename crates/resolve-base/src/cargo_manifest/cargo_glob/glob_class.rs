pub(super) struct GlobClass {
    pub(super) ranges: Vec<(u16, u16)>,
    pub(super) negated: bool,
    pub(super) posix: bool,
    pub(super) end: usize,
    pub(super) closed: bool,
    pub(super) valid: bool,
}
