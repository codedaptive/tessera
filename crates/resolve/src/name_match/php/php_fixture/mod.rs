//! Fixtures for the PHP type model's tests: a PHP node with its lines, a project of files and nodes, Laravel's
//! Eloquent hierarchy, and a declared node looked up by name.

mod decl;
mod eloquent;
mod php;
mod project;
pub(super) use decl::decl;
pub(super) use eloquent::eloquent;
pub(super) use php::php;
pub(super) use project::project;
