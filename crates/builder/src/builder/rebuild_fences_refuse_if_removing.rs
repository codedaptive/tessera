//! `RebuildFences::refuse_if_removing` (4fdda779 fences.ts:120-126).

use std::path::Path;

use super::RebuildFences;

impl RebuildFences {
    /// Refuses ("the index of <root> is being removed", `root` as the caller spelled it) when `is_removing`. Meant
    /// for a job that would open `root`, to run when it is asked for and again when it starts; only `seed_job` calls
    /// it so far (through `seed_job_with`), at job start, for its source and its target.
    pub(crate) fn refuse_if_removing(&self, root: &str) -> Result<(), String> {
        if self.is_removing(Path::new(root)) {
            Err(format!("the index of {root} is being removed"))
        } else {
            Ok(())
        }
    }
}
