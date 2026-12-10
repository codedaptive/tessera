//! Resolve's bridge copy of tests/tools/served_name.rs, for the #[path]-included tools indexed_repo.rs; dropped in the post-0.2.0 bridge follow-up once indexed_repo's import is gone.
//! `served_name`: the name the server's registry holds a tool under, from its bare name. Until the server lane renames
//! the tools it registers, cli's `tool_registry` keys them `codegraph_<name>`; a bare name the registry does not hold
//! is looked up under that prefix. Drop this, and call with the bare name, once the registry holds the bare names.

use ::cli::registry::tool_registry;

/// `name` when the registry holds it, or `codegraph_<name>` when only that is held; any other name comes back as given
/// (a test's own tool, such as the session probe).
pub fn served_name(name: &str) -> String {
    let registry = tool_registry();
    let prefixed = format!("codegraph_{name}");
    if registry.get(name).is_none() && registry.get(&prefixed).is_some() {
        return prefixed;
    }
    name.to_string()
}
