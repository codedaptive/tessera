//! The recording test builder's `ProjectBuilder` implementation.

use super::test_builder::RecordingBuilder;
use super::{ProjectBuilder, ProjectEnsureOutcome};
use crate::sync::BuilderFreshness;
use std::path::Path;

impl ProjectBuilder for RecordingBuilder {
    fn ensure(&self, project_path: &Path, anchor_root: &Path) -> ProjectEnsureOutcome {
        record(
            self,
            format!("ensure {} {}", project_path.display(), anchor_root.display()),
        );
        self.outcome.lock().unwrap().clone()
    }

    fn freshness(&self, root: &Path) -> Option<BuilderFreshness> {
        self.fresh
            .lock()
            .unwrap()
            .as_ref()
            .filter(|fresh| Path::new(&fresh.root) == root)
            .cloned()
    }

    fn release(&self, root: &Path) {
        record(self, format!("release {}", root.display()));
    }

    fn stop(&self) {
        record(self, "stop".to_string());
    }
}

fn record(builder: &RecordingBuilder, line: String) {
    builder.asked.lock().unwrap().push(line);
}
