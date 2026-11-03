//! Integration tests for `tessera::extract`: each of the kernel's 20 languages extracts a fixture taken from the
//! fork's `__tests__/fixtures` (commit f2b04c92) to the nodes, edges and references pinned in `golden/`; XML, yaml,
//! twig and properties files, the Vue, Svelte, Astro and Razor components, and the Liquid templates and Shopify JSON
//! templates from the fork's tests through `extract_markup_file` (`markup_fixtures`, `sfc_fixtures`,
//! `liquid_fixtures`; `jsonc_crate_comparison` shows why that JSON is not read with the `jsonc-parser` crate); and
//! file discovery over throwaway trees and git repos built in each test, against the file sets the fork's tests pin.
//! Project-config tests exercise the public loaders, shared cache and opt-in writer, passing loaded settings to
//! discovery and language detection; deprioritize coverage validates patterns, not ranking consumers.

mod discovery_git_repos;
mod discovery_scope;
mod discovery_support;
mod discovery_walk;
mod discovery_workspaces;
mod golden_case;
mod jsonc_crate_comparison;
mod kernel_fixtures;
mod liquid_fixtures;
mod markup_fixtures;
mod project_config_cache;
mod project_config_deprioritize;
mod project_config_exclude;
mod project_config_extension_mapping;
mod project_config_include;
mod project_config_include_ignored;
mod project_config_support;
mod sfc_fixtures;
