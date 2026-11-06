//! `Engine::stop`.

use super::Engine;

impl Engine {
    /// Lets go of every open project and ends every status change-count measurement, waiting for both.
    /// They run together so shutdown also releases measurement workers that can hold the index or project
    /// directory. This does not stop the builder; its owner is responsible for stopping it. Both operations
    /// tolerate repeat calls.
    pub fn stop(&self) {
        std::thread::scope(|scope| {
            scope.spawn(::repo_state::end_freshness_measurements);
            self.projects.close_all();
        });
    }
}
