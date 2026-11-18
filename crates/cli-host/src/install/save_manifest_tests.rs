mod integration {
    use super::super::{harness::Harness, install_manifest::InstallManifest, item_kind::ItemKind, manifest_item::ManifestItem, save_manifest::save_manifest};
    use serde_json::{json, Value};
    use shared::test_support::TempDir;
    use std::path::Path;

    #[test]
    fn zit_writes_items_with_only_the_fields_each_has() {
        let t = TempDir::new("save-manifest");
        let mcp = ManifestItem { harness: Some(Harness::Codex), command: Some("/b/tessera".into()), created_file: true, ..ManifestItem::new(ItemKind::Mcp, Path::new("/h/.codex/config.toml")) };
        let link = ManifestItem { target: Some("/b/tessera".into()), ..ManifestItem::new(ItemKind::Link, Path::new("/b/ts")) };
        let manifest = InstallManifest { path: t.join("state/tessera/install.json"), items: vec![ManifestItem::new(ItemKind::Dir, Path::new("/b")), link, mcp] };
        save_manifest(&manifest).unwrap();
        let text = std::fs::read_to_string(t.join("state/tessera/install.json")).unwrap();
        assert!(text.ends_with("}\n"));
        assert_eq!(serde_json::from_str::<Value>(&text).unwrap(), json!({"items": [
            {"kind": "dir", "path": "/b"},
            {"kind": "link", "path": "/b/ts", "target": "/b/tessera"},
            {"kind": "mcp", "path": "/h/.codex/config.toml", "harness": "codex", "command": "/b/tessera", "created_file": true},
        ]}));
    }
}
