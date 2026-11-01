//! Test-only: a `ProjectBuilder` that records what it was asked, so a test sees when the server asks it.

use super::ProjectBuilder;
use std::path::Path;
use std::sync::Mutex;

/// Every request in order, as `ensure <project_path> <anchor_root>`, `release <root>` and `stop`.
#[derive(Default)]
pub struct RecordingBuilder {
    pub asked: Mutex<Vec<String>>,
}

impl RecordingBuilder {
    pub fn asked(&self) -> Vec<String> {
        self.asked.lock().unwrap().clone()
    }

    fn record(&self, line: String) {
        self.asked.lock().unwrap().push(line);
    }
}

impl ProjectBuilder for RecordingBuilder {
    fn ensure(&self, project_path: &Path, anchor_root: &Path) {
        self.record(format!(
            "ensure {} {}",
            project_path.display(),
            anchor_root.display()
        ));
    }

    fn release(&self, root: &Path) {
        self.record(format!("release {}", root.display()));
    }

    fn stop(&self) {
        self.record("stop".to_string());
    }
}
