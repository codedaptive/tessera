//! `OpenProjects::close_all`.

use super::OpenProjects;
use std::path::PathBuf;

impl OpenProjects {
    /// Closes the table for good, on server shutdown: every project is let go (each closes when the last call
    /// using it finishes) and its root told to the release hook, later opens are refused, and the idle closer
    /// ends.
    pub fn close_all(&self) {
        let rows = {
            let mut table = self.table.lock().unwrap_or_else(|e| e.into_inner());
            table.closed = true;
            self.changed.notify_all();
            std::mem::take(&mut table.rows)
        };
        let roots: Vec<PathBuf> = rows.iter().map(|row| row.root.clone()).collect();
        drop(rows);
        self.tell_released(&roots);
    }
}
