//! `OpenProjects::idle_timeout`.

use super::OpenProjects;
use std::time::Duration;

impl OpenProjects {
    /// How long a project may go unused before it is closed; None for never.
    pub fn idle_timeout(&self) -> Option<Duration> {
        self.idle
    }
}
