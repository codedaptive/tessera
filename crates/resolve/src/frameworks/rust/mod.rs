//! Rust naming conventions, module resolution using the shared Cargo workspace map, and HTTP route extraction.

mod extract_rust;
mod pick_rust_name;
mod push_rust_route;
mod resolve_rust;
mod resolve_rust_module;
mod rust_actix_routes;
mod rust_attribute_routes;
mod rust_axum_routes;
mod rust_framework;

pub(crate) use rust_framework::RustFramework;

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
