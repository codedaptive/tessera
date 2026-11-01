use super::parse_target_paths::parse_target_paths;

#[test]
fn lib_and_bin_paths_are_read_from_their_tables() {
    let toml = "[package]\npath = \"no\"\n[lib]\npath = \"src\\core.rs\" # the core\n[[bin]]\nname = \"rg\"\npath = \"crates/core/main.rs\"\n[[bin]]\npath = 'b.rs'\n";
    let paths = parse_target_paths(toml);
    assert_eq!(paths.lib.as_deref(), Some("src/core.rs"));
    assert_eq!(paths.bins, ["crates/core/main.rs", "b.rs"]);
}
