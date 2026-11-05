//! Rust naming conventions, Cargo workspace crate roots and HTTP route extraction.

pub(crate) mod cargo_glob;
mod expand_rust_members;
mod extract_rust;
mod pick_rust_name;
mod push_rust_route;
mod resolve_rust;
mod resolve_rust_module;
mod rust_actix_routes;
mod rust_attribute_routes;
mod rust_axum_routes;
mod rust_framework;
mod rust_framework_crate_map;

pub(crate) use rust_framework::RustFramework;

#[cfg(test)]
mod expand_rust_members_tests;
#[cfg(test)]
mod extract_rust_tests;
#[cfg(test)]
mod pick_rust_name_tests;
#[cfg(test)]
mod push_rust_route_tests;
#[cfg(test)]
mod resolve_rust_tests;
#[cfg(test)]
mod resolve_rust_module_tests;
#[cfg(test)]
mod rust_actix_routes_tests;
#[cfg(test)]
mod rust_attribute_routes_tests;
#[cfg(test)]
mod rust_axum_routes_tests;
#[cfg(test)]
mod rust_framework_tests;
#[cfg(test)]
mod rust_framework_crate_map_tests;
