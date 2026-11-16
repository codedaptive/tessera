//! `OpenProjects::ask_pin_check`, for `close_idle`.

use super::OpenProjects;
use std::collections::HashMap;
use std::path::PathBuf;
use std::time::{Duration, Instant};

impl OpenProjects {
    /// The pin check's answer for each root idle and unused as of `now`, asked once per root with the table's
    /// lock dropped (the check may read files, or the table); None when no check is set.
    pub(super) fn ask_pin_check(
        &self,
        now: Instant,
        idle: Duration,
    ) -> Option<HashMap<PathBuf, bool>> {
        let check = self.pin_check.get()?;
        let candidates: Vec<PathBuf> = {
            let table = self.table.lock().unwrap_or_else(|e| e.into_inner());
            table
                .rows
                .iter()
                .filter(|r| r.is_idle_and_unused(now, idle))
                .map(|r| r.root.clone())
                .collect()
        };
        Some(
            candidates
                .into_iter()
                .map(|root| {
                    let pinned = check(&root);
                    (root, pinned)
                })
                .collect(),
        )
    }
}
