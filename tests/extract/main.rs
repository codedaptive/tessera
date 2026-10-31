//! Integration tests for `tessera::extract`: each of the kernel's 20 languages extracts a fixture taken from the
//! fork's `__tests__/fixtures` (commit f2b04c92) to the nodes, edges and references pinned in `golden/`; XML, yaml,
//! twig and properties files, the Vue, Svelte, Astro and Razor components, and the Liquid templates and Shopify JSON
//! templates from the fork's tests through `extract_markup_file` (`markup_fixtures`, `sfc_fixtures`,
//! `liquid_fixtures`; `jsonc_crate_comparison` shows why that JSON is not read with the `jsonc-parser` crate); and
//! file discovery over throwaway trees and git repos built in each test, against the file sets the fork's tests pin.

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
mod sfc_fixtures;
