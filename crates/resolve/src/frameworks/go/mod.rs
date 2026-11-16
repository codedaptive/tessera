//! The Go framework resolver (fork 4fdda779 src/resolution/frameworks/go.ts): Gin, Echo, Fiber, Chi and net/http routes.

mod extract_go_tail_ident;
mod go_framework;
mod go_routes;
mod match_go122_method_pattern;

pub(super) use go_framework::GoFramework;

#[cfg(test)]
mod go_framework_tests;
#[cfg(test)]
mod go_routes_tests;
#[cfg(test)]
mod match_go122_method_pattern_tests;
#[cfg(test)]
mod extract_go_tail_ident_tests;
