use super::GoPackages;
use ::resolve_base::context::MemoryContext;

#[test]
fn clear_discards_memoized_module_and_file_contents() {
    // Fork index.ts:791-828 and name-matcher.ts:26742-26763, cache reset.
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("go.mod", "module example.com/old");
    ctx.add_disk_file("mux.go", "import \"fmt\"\n");
    let mut packages = GoPackages::default();
    assert_eq!(packages.nearest_module(&ctx, "").unwrap().module_path, "example.com/old");
    assert_eq!(packages.imports(&ctx, "mux.go")[0].local_name, "fmt");
    assert_eq!(packages.lines(&ctx, "mux.go").unwrap()[0], "import \"fmt\"");
    ctx.add_disk_file("go.mod", "module example.com/new");
    ctx.add_disk_file("mux.go", "import \"net/http\"\n");
    packages.clear();
    assert_eq!(packages.nearest_module(&ctx, "").unwrap().module_path, "example.com/new");
    assert_eq!(packages.imports(&ctx, "mux.go")[0].local_name, "http");
    assert_eq!(packages.lines(&ctx, "mux.go").unwrap()[0], "import \"net/http\"");
}
