//! The cycles answer over an opened index: report and status, read through the real store.

use super::answer_cycles;

mod integration {
    use super::*;
    use super::super::super::support::NavArgs;
    use ::cli_support::UNICODE_GLYPHS;
    use ::shared::Language;
    use ::tool_support::project::test_project::TestProject;

    fn answer(json: bool) -> (Result<i32, String>, String) {
        let project = TestProject::new("cycles-answer", &[("src/a.ts", Language::Typescript, 2), ("src/b.ts", Language::Typescript, 2)], false);
        let opened = project.open();
        let mut options = NavArgs::default();
        if json {
            options.options.insert("--json".to_string(), "true".to_string());
        }
        let mut out = Vec::new();
        let status = answer_cycles(&opened, &options, &UNICODE_GLYPHS, &mut out);
        opened.close().unwrap();
        (status, String::from_utf8(out).unwrap())
    }

    #[test]
    fn rit_no_import_edges_is_the_ok_line_and_status_zero() {
        // fork 4fdda779 src/bin/codegraph.ts:3177-3178 and 3192: no cycles print the ok line and leave the exit code 0.
        assert_eq!(answer(false), (Ok(0), "✓ No circular imports found\n".to_string()));
    }

    #[test]
    fn rit_no_import_edges_with_json_is_count_zero_and_status_zero() {
        // fork 4fdda779 src/bin/codegraph.ts:3176 and 3192.
        assert_eq!(answer(true), (Ok(0), "{\n  \"count\": 0,\n  \"cycles\": []\n}\n".to_string()));
    }
}
