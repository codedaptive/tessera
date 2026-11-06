//! store's modules from the store lane.

mod file_name_stem;
mod import_path_keys;
mod member_tail;
mod module_reference_keys;
mod module_tail;
mod path_stem;
mod reference_name_tail;
pub use import_path_keys::import_path_keys;
pub use member_tail::member_tail;
pub use module_reference_keys::module_reference_keys;
pub use module_tail::module_tail;
pub use reference_name_tail::reference_name_tail;
#[cfg(test)]
mod file_name_stem_tests;
#[cfg(test)]
mod import_path_keys_tests;
#[cfg(test)]
mod member_tail_tests;
#[cfg(test)]
mod module_reference_keys_tests;
#[cfg(test)]
mod module_tail_tests;
#[cfg(test)]
mod path_stem_tests;
#[cfg(test)]
mod reference_name_tail_tests;
