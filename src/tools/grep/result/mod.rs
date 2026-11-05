//! grep's result types: plain data. Their one JSON form is `grep::format::grep_result_json`.

mod grep_group;
mod grep_hit;
mod grep_result;
mod grep_saved;
mod grep_symbol_ref;
mod grep_truncated;
pub use grep_group::GrepGroup;
pub use grep_hit::GrepHit;
pub use grep_result::GrepResult;
pub use grep_saved::GrepSaved;
pub use grep_symbol_ref::GrepSymbolRef;
pub use grep_truncated::GrepTruncated;
