//! Projects on demand (spec item 2): the table of open projects a server holds, each opened when a call needs it
//! and closed after it has gone unused for the idle timeout (10 minutes) unless its root is pinned
//! (`set_pin_check`), or when a client asks for its release, pinned or not.
//! The project handle is a trait: the server serves `::tool_support::project::IndexedProject` (opened by
//! `::tool_support::project::open_indexed_project`, given by the CLI), and the stand-in `FakeProject` serves the tests.
//! A table may tell a hook each root it lets go of (`with_release_hook`): the server's releases it from the
//! index builder.

mod fake_project;
mod fake_project_handle;
pub mod open_fake_project;
mod open_project;
mod open_project_is_idle_and_unused;
mod open_projects;
mod open_projects_ask_pin_check;
mod open_projects_close_all;
mod open_projects_close_idle;
mod open_projects_idle_timeout;
mod open_projects_new;
mod open_projects_next_due;
mod open_projects_open;
mod open_projects_release;
mod open_projects_roots;
mod open_projects_set_pin_check;
mod open_projects_tell_released;
mod open_projects_with_release_hook;
pub mod project_as_any;
mod project_handle;
mod project_idle_env;
pub mod project_idle_timeout;
mod project_opener;
mod project_table;
pub mod spawn_idle_closer;
pub use fake_project::FakeProject;
pub use open_fake_project::open_fake_project;
pub use open_projects::OpenProjects;
pub use project_as_any::project_as_any;
pub use project_handle::ProjectHandle;
pub use project_idle_env::PROJECT_IDLE_ENV;
pub use project_idle_timeout::project_idle_timeout;
pub use project_opener::ProjectOpener;
pub use spawn_idle_closer::spawn_idle_closer;
use open_project::OpenProject;
use project_table::ProjectTable;
#[cfg(test)]
mod test_opener;
#[cfg(test)]
mod fake_project_handle_tests;
#[cfg(test)]
mod fake_project_tests;
#[cfg(test)]
mod open_fake_project_tests;
#[cfg(test)]
mod open_project_tests;
#[cfg(test)]
mod open_project_is_idle_and_unused_tests;
#[cfg(test)]
mod open_projects_ask_pin_check_tests;
#[cfg(test)]
mod open_projects_close_all_tests;
#[cfg(test)]
mod open_projects_close_idle_tests;
#[cfg(test)]
mod open_projects_idle_timeout_tests;
#[cfg(test)]
mod open_projects_new_tests;
#[cfg(test)]
mod open_projects_next_due_tests;
#[cfg(test)]
mod open_projects_open_tests;
#[cfg(test)]
mod open_projects_release_tests;
#[cfg(test)]
mod open_projects_set_pin_check_tests;
#[cfg(test)]
mod open_projects_roots_tests;
#[cfg(test)]
mod open_projects_tell_released_tests;
#[cfg(test)]
mod open_projects_tests;
#[cfg(test)]
mod open_projects_with_release_hook_tests;
#[cfg(test)]
mod project_as_any_tests;
#[cfg(test)]
mod project_handle_tests;
#[cfg(test)]
mod project_idle_env_tests;
#[cfg(test)]
mod project_idle_timeout_tests;
#[cfg(test)]
mod project_opener_tests;
#[cfg(test)]
mod project_table_tests;
#[cfg(test)]
mod spawn_idle_closer_tests;
