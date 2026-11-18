mod integration {
    use super::super::{harness::Harness, install_manifest::InstallManifest, item_kind::ItemKind, write_skill::write_skill};
    use shared::test_support::TempDir;

    #[test]
    fn zit_writes_the_named_skill_and_leaves_a_foreign_one() {
        let t = TempDir::new("write-skill");
        let mut manifest = InstallManifest { path: t.join("state/install.json"), items: Vec::new() };
        let path = t.join("home/.claude/skills/tessera/SKILL.md");
        let mut out = Vec::new();
        write_skill(&path, Harness::Claude, &mut manifest, &mut out).unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.starts_with("---\nname: tessera\n"));
        assert!(text.contains("`tessera init`") && !text.contains("{program}"));
        let skill = manifest.items.iter().find(|item| item.kind == ItemKind::Skill).unwrap();
        assert_eq!((skill.path.clone(), skill.harness), (path.clone(), Some(Harness::Claude)));
        let foreign = t.join("home/.cursor/skills/tessera/SKILL.md");
        std::fs::create_dir_all(foreign.parent().unwrap()).unwrap();
        std::fs::write(&foreign, "theirs").unwrap();
        write_skill(&foreign, Harness::Cursor, &mut manifest, &mut out).unwrap();
        assert_eq!(std::fs::read_to_string(&foreign).unwrap(), "theirs");
        assert!(String::from_utf8(out).unwrap().contains("skipped the cursor skill"));
    }
}
