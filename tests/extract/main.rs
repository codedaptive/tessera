//! Integration tests for `tessera::extract`: each of the kernel's 20 languages extracts a fixture taken from the
//! fork's `__tests__/fixtures` (commit f2b04c92) to the nodes, edges and references pinned in `golden/`; and file
//! discovery over throwaway trees and git repos built in each test, against the file sets the fork's tests pin.

mod discovery_git_repos;
mod discovery_scope;
mod discovery_support;
mod discovery_walk;
mod discovery_workspaces;
mod golden_case;
mod kernel_fixtures;
