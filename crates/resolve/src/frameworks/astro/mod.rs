//! The Astro framework resolver (fork 4fdda779 src/resolution/frameworks/astro.ts:16-220): `src/pages/` routes, the
//! `Astro` global, `astro:*` virtual modules and component references.

mod astro_framework;
mod astro_route_path;
mod detect_astro;
mod extract_astro_routes;
mod in_referencing_folder;
mod page_component_ref;
mod resolve_astro;
mod resolve_astro_component;
mod resolve_page_component;
pub(super) use astro_framework::AstroFramework;
#[cfg(test)]
mod astro_framework_tests;
#[cfg(test)]
mod detect_astro_tests;
#[cfg(test)]
mod resolve_astro_tests;
#[cfg(test)]
mod resolve_astro_component_tests;
#[cfg(test)]
mod in_referencing_folder_tests;
#[cfg(test)]
mod page_component_ref_tests;
#[cfg(test)]
mod resolve_page_component_tests;
#[cfg(test)]
mod astro_route_path_tests;
#[cfg(test)]
mod extract_astro_routes_tests;
