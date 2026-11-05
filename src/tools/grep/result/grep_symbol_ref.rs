/// Port of grep-core.ts `GrepSymbolRef`: the symbol enclosing a group's hits. Plain data; its JSON is written
/// by `grep_result_json`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GrepSymbolRef {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub path: String,
    pub span: String,
}
