//! Go package and type lookup.

mod find_go_module_for_import;
mod go_dir_of;
mod go_dot_imports;
mod go_file_imports;
mod go_import;
mod go_import_package_dir;
mod go_mod_module_path;
mod go_module;
mod go_module_package_dir;
mod go_package_dir;
mod go_package_types;
mod go_packages;
mod go_packages_bare_type_dir;
mod go_packages_clear;
mod go_packages_dot_imports;
mod go_packages_imports;
mod go_packages_lines;
mod go_packages_modules;
mod go_packages_nearest_module;
mod go_packages_package_dir;
mod is_go_type_kind;
pub(crate) mod scope;

pub(super) use find_go_module_for_import::find_go_module_for_import;
pub(super) use go_file_imports::go_file_imports;
pub(super) use go_import::GoImport;
pub(super) use go_import_package_dir::go_import_package_dir;
pub(super) use go_mod_module_path::go_mod_module_path;
pub(super) use go_module::GoModule;
pub(super) use go_module_package_dir::go_module_package_dir;
pub(super) use go_package_dir::go_package_dir;
pub(super) use go_package_types::go_package_types;
pub(super) use go_packages::GoPackages;
pub(super) use is_go_type_kind::is_go_type_kind;
use go_dir_of::go_dir_of;
use go_dot_imports::GoDotImports;

#[cfg(test)]
mod find_go_module_for_import_tests;
#[cfg(test)]
mod go_dir_of_tests;
#[cfg(test)]
mod go_file_imports_tests;
#[cfg(test)]
mod go_import_package_dir_tests;
#[cfg(test)]
mod go_mod_module_path_tests;
#[cfg(test)]
mod go_module_package_dir_tests;
#[cfg(test)]
mod go_package_dir_tests;
#[cfg(test)]
mod go_package_types_tests;
#[cfg(test)]
mod go_packages_bare_type_dir_tests;
#[cfg(test)]
mod go_packages_clear_tests;
#[cfg(test)]
mod go_packages_dot_imports_tests;
#[cfg(test)]
mod go_packages_imports_tests;
#[cfg(test)]
mod go_packages_lines_tests;
#[cfg(test)]
mod go_packages_modules_tests;
#[cfg(test)]
mod go_packages_nearest_module_tests;
#[cfg(test)]
mod go_packages_package_dir_tests;
#[cfg(test)]
mod is_go_type_kind_tests;
