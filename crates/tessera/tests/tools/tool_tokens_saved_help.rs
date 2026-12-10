//! Savings help in each served tool definition.
use super::tokens_saved_session::tool;

fn help_case(name: &str) {
    let definition = tool(name).definition();
    let description = definition["description"].as_str().unwrap();
    for token in ["characters / 4", "savings_line", "CCTING_TOKENS_SAVED", "savings.jsonl", "[ccting] saved ≈ N tokens (estimate)"] {
        assert!(description.contains(token), "{name}: missing {token:?}");
    }
    for forbidden in ["tell the user", "🌱"] {
        assert!(!description.contains(forbidden), "{name}: {forbidden:?}");
    }
}

macro_rules! cases {
    ($($test:ident: $name:literal),+ $(,)?) => { $(#[test] fn $test() { help_case($name); })+ };
}
cases! {
    tokens_saved_help_search: "search",
    tokens_saved_help_callers: "callers",
    tokens_saved_help_node: "node",
    tokens_saved_help_explore: "explore",
}
