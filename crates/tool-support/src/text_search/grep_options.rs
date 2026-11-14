/// Port of grep-core.ts `GrepOptions`, including the ripgrep executable override.
#[derive(Debug, Clone)]
pub struct GrepOptions {
    pub in_prefix: Option<String>,
    pub fixed: bool,
    pub ignore_case: bool,
    pub max_hits: usize,
    pub rg_path: Option<String>,
    pub batch_bytes: usize,
    pub strict: bool,
    pub focus: Option<Vec<String>>,
}
