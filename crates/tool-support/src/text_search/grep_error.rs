/// Port of grep-core.ts's pattern, scope, missing-rg and search failures. Nothing in tools
/// constructs `RgMissing` (the search runs in process); server's cli-host still matches it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GrepError {
    Pattern(String),
    Scope(String),
    RgMissing(String),
    Failed(String),
}

impl std::error::Error for GrepError {}
