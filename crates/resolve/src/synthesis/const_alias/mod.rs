//! The const-alias synthesis pass: a module-level value linked to the functions its initializer hands on (fork
//! 4fdda779 src/resolution/const-alias-synthesizer.ts).

mod alias_target;
mod aliased_paths;
mod const_alias_edges;
mod has_const_alias_shape;

pub(crate) use aliased_paths::aliased_paths;
pub use const_alias_edges::const_alias_edges;
pub(crate) use has_const_alias_shape::has_const_alias_shape;

#[cfg(test)]
mod aliased_paths_tests;
#[cfg(test)]
mod has_const_alias_shape_tests;
