//! The fixed decimal precisions used by explore's fork output.
#[derive(Clone, Copy)]
pub(super) enum FixedPrecision {
    One,
    Two,
    Five,
}
