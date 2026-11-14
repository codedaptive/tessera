/// Port of grep-core.ts's pattern, scope, missing-rg and search failures.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GrepError {
    Pattern(String),
    Scope(String),
    RgMissing(String),
    Failed(String),
}

impl std::error::Error for GrepError {}
