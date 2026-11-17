//! `rust_file_under`: is a Rust file inside a file's module?

use super::rust_path_claim::rust_path_claim;
use crate::rust::RustCx;

/// How many `#[path]` claims the check follows up from `file`, as the fork does.
const MAX_CLAIMS: usize = 8;

/// Whether the Rust file `file` is inside the module whose file is `owner_file` and whose submodules live under
/// `owner_dir` (fork 4fdda779 name-matcher.ts:3036-3052): below that directory, or loaded by a `#[path]` declaration
/// written inside it, followed up through each file's one claim (fast-mlsirm's `tests/unit/scaling_tests.rs` is
/// `scaling.rs`'s `mod tests`, and sees its private items).
pub(crate) fn rust_file_under(file: &str, owner_dir: &str, owner_file: &str, cx: RustCx) -> bool {
    let prefix = format!("{owner_dir}/");
    let mut f = file.to_string();
    for i in 0..MAX_CLAIMS {
        if f.starts_with(&prefix) || (i > 0 && f == owner_file) {
            return true;
        }
        let Some(claim) = rust_path_claim(&f, cx) else {
            return false;
        };
        f = claim.file;
    }
    false
}
