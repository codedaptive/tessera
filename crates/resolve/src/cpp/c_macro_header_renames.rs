//! `c_macro_header_renames`: the names the project's headers rename by macro, read in one pass.

use std::collections::HashSet;

use super::index_c_macro_renames::index_c_macro_renames;
use super::is_c_header_file::is_c_header_file;
use ::resolve_base::context::ResolutionContext;

/// How much header text one pass reads (fork `HEADER_SCAN_BUDGET`, c-macro-renames.ts:38-39: redis has 2 MB of
/// headers, rocksdb 9 MB, betaflight 109 MB, a vendor's register maps far more). Counted here in bytes where the fork
/// counts UTF-16 units; the two agree on ASCII source.
const HEADER_SCAN_BUDGET: usize = 16_000_000;

/// The macro names the indexed headers rename, read in the context's file order until the budget is spent (the fork's
/// header pass in `memoFor`, c-macro-renames.ts:58-74). A header that cannot be read costs nothing.
pub(super) fn c_macro_header_renames(ctx: &dyn ResolutionContext) -> HashSet<String> {
    let mut names = HashSet::new();
    let mut budget = HEADER_SCAN_BUDGET;
    for file in ctx.get_all_files().iter().filter(|f| is_c_header_file(f)) {
        if budget == 0 {
            break;
        }
        let Some(source) = ctx.read_file(file) else {
            continue;
        };
        index_c_macro_renames(&source, &mut names);
        budget = budget.saturating_sub(source.len());
    }
    names
}
