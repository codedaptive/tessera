//! Integration tests for `tessera::extract`: each of the kernel's 20 languages extracts a fixture taken from the
//! fork's `__tests__/fixtures` (commit f2b04c92) to the nodes, edges and references pinned in `golden/`.

mod golden_case;
mod kernel_fixtures;
