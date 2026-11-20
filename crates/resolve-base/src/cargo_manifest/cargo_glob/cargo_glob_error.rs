#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum CargoGlobError {
    TooLong { units: usize },
    Throws { reason: String },
}
