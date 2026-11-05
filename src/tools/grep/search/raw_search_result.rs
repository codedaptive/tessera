use super::RawHit;
use crate::tools::grep::result::GrepTruncated;

/// Port of grep-core.ts `RawSearchResult`: retained hits before freshness and symbol attribution.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RawSearchResult {
    pub pattern: String,
    pub files_searched: usize,
    pub hits: Vec<RawHit>,
    pub truncated: GrepTruncated,
}
