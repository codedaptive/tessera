mod integration {
    use super::super::{
        changed_module_configs, module_config_digest, module_config_snapshot,
        parse_module_config_snapshot,
    };
    use crate::test_support::DiskFake;
    use std::collections::BTreeMap;

    const ROOT: &str = r#"{"extends":"./tsconfig.base.json"}"#;
    const BASE: &str = r#"{"extends":"../shared/base.json"}"#;
    const SHARED: &str = r#"{"compilerOptions":{"paths":{"@shared/*":["src/*"]}}}"#;

    #[test]
    fn zit_snapshot_records_the_entire_extends_chain_and_absent_root_candidate() {
        let ctx = DiskFake::new(
            "/w/project",
            &[
                ("tsconfig.json", ROOT.into()),
                ("tsconfig.base.json", BASE.into()),
                ("../shared/base.json", SHARED.into()),
            ],
            &[],
        );
        let snapshot = module_config_snapshot(&ctx, None);
        let expected = BTreeMap::from([
            (
                "../shared/base.json".to_string(),
                module_config_digest(SHARED),
            ),
            ("jsconfig.json".to_string(), "absent".to_string()),
            ("tsconfig.base.json".to_string(), module_config_digest(BASE)),
            ("tsconfig.json".to_string(), module_config_digest(ROOT)),
        ]);
        assert_eq!(snapshot, serde_json::to_string(&expected).unwrap());
        assert_eq!(parse_module_config_snapshot(Some(&snapshot)), expected);
    }

    #[test]
    fn zit_snapshot_retains_previous_keys_and_reads_their_current_values() {
        let ctx = DiskFake::new(
            "/w/project",
            &[("packages/x/tsconfig.json", "{}".into())],
            &[],
        );
        let previous = r#"{"packages/x/tsconfig.json":"old","packages/gone/tsconfig.json":"old"}"#;
        let snapshot = module_config_snapshot(&ctx, Some(previous));
        let expected = BTreeMap::from([
            ("jsconfig.json".to_string(), "absent".to_string()),
            (
                "packages/gone/tsconfig.json".to_string(),
                "absent".to_string(),
            ),
            (
                "packages/x/tsconfig.json".to_string(),
                "fe44a8cccd89edae".to_string(),
            ),
            ("tsconfig.base.json".to_string(), "absent".to_string()),
            ("tsconfig.json".to_string(), "absent".to_string()),
        ]);
        assert_eq!(snapshot, serde_json::to_string(&expected).unwrap());
        assert_eq!(parse_module_config_snapshot(Some(&snapshot)), expected);
    }

    #[test]
    fn zit_snapshot_strict_edit_is_unchanged_but_paths_edit_identifies_parent() {
        let strict = r#"{"compilerOptions":{"strict":true,"paths":{"@shared/*":["src/*"]}}}"#;
        let paths = r#"{"compilerOptions":{"paths":{"@shared/*":["lib/*"]}}}"#;
        let original = DiskFake::new(
            "/w/project",
            &[
                ("tsconfig.json", ROOT.into()),
                ("tsconfig.base.json", BASE.into()),
                ("../shared/base.json", SHARED.into()),
            ],
            &[],
        );
        let strict_edit = DiskFake::new(
            "/w/project",
            &[
                ("tsconfig.json", ROOT.into()),
                ("tsconfig.base.json", BASE.into()),
                ("../shared/base.json", strict.into()),
            ],
            &[],
        );
        let paths_edit = DiskFake::new(
            "/w/project",
            &[
                ("tsconfig.json", ROOT.into()),
                ("tsconfig.base.json", BASE.into()),
                ("../shared/base.json", paths.into()),
            ],
            &[],
        );
        let before = module_config_snapshot(&original, None);
        let after_strict = module_config_snapshot(&strict_edit, Some(&before));
        let after_paths = module_config_snapshot(&paths_edit, Some(&before));
        assert!(changed_module_configs(Some(&before), &after_strict).is_empty());
        assert_eq!(
            changed_module_configs(Some(&before), &after_paths),
            ["../shared/base.json"]
        );
    }

    #[test]
    fn zit_snapshot_without_configs_contains_three_absent_root_names() {
        let ctx = DiskFake::new("/w/project", &[], &[]);
        let snapshot = module_config_snapshot(&ctx, None);
        let expected = BTreeMap::from([
            ("jsconfig.json".to_string(), "absent".to_string()),
            ("tsconfig.base.json".to_string(), "absent".to_string()),
            ("tsconfig.json".to_string(), "absent".to_string()),
        ]);
        assert_eq!(
            snapshot,
            r#"{"jsconfig.json":"absent","tsconfig.base.json":"absent","tsconfig.json":"absent"}"#
        );
        assert_eq!(parse_module_config_snapshot(Some(&snapshot)), expected);
    }
}
