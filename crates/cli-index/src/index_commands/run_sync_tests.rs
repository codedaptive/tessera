use super::run_sync;
use super::run_sync::report;
use crate::index_support::IndexOptions;
use ::builder::{BuildAnswer, SyncAnswer};
use ::cli_support::ASCII_GLYPHS;
use ::cli_support::ServeEnv;
use ::shared::test_support::TempDir;

#[test]
fn rit_ansi_uninitialized_sync_colors_error_glyph() {
    let tmp = TempDir::new("cli-sync-ansi");
    let g = ::cli_support::Glyphs { colors: ::cli_support::ANSI_COLORS, ..::cli_support::UNICODE_GLYPHS };
    let mut err = Vec::new();
    assert_eq!(run_sync(&tmp.path, &IndexOptions::default(), &ServeEnv::default(), &g, &mut Vec::new(), &mut err).unwrap(), 1);
    assert_eq!(String::from_utf8(err).unwrap(), format!("\x1b[31m✗\x1b[0m CodeGraph not initialized in {}\n", tmp.path.display()));
}

#[test]
fn rit_quiet_uninitialized_sync_fails_silently_and_normal_sync_names_the_project() {
    let tmp = TempDir::new("cli-sync-missing");
    for quiet in [false, true] {
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let status = run_sync(&tmp.path, &IndexOptions { quiet, ..IndexOptions::default() }, &ServeEnv::default(), &ASCII_GLYPHS, &mut out, &mut err).unwrap();
        assert_eq!(status, 1); assert!(out.is_empty());
        assert_eq!(err.is_empty(), quiet);
    }
}

fn answer(success: bool, added: &[&str], resolution_error: Option<&str>) -> SyncAnswer {
    SyncAnswer { success, cancelled: false, files_checked: 0, added: added.iter().map(|f| (*f).into()).collect(),
        modified: vec![], removed: vec![], unchanged: 0, failed: vec![], nodes_removed: 0, edges_reattached: 0,
        references_resurrected: 0, warnings: vec![],
        extraction: BuildAnswer { success, cancelled: false, files_discovered: 0, files_indexed: 0,
            files_unsupported: 0, files_skipped: 0, files_errored: 0, nodes_created: 1234, edges_created: 0,
            references_stored: 0, errors: vec![], resolution_error: resolution_error.map(Into::into), total_ms: 1500.0,
            warnings: vec![] } }
}

#[test]
fn report_prints_the_summary_or_returns_the_failure_and_quiet_answers_with_the_status_alone() {
    let synced = answer(true, &["a.py"], None);
    let failed = answer(false, &[], Some("boom"));
    let rows: [(&str, &SyncAnswer, bool, Result<i32, &str>, &str); 4] = [
        ("success", &synced, false, Ok(0), "[OK] Synced 1 changed files\n[i] Added: 1 - 1,234 nodes in 1.5s\nDone\n"),
        ("failed", &failed, false, Err("boom"), ""),
        ("failed quiet", &failed, true, Ok(1), ""),
        ("success quiet", &synced, true, Ok(0), ""),
    ];
    for (name, answer, quiet, expected, stdout) in rows {
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let status = report(answer, &IndexOptions { quiet, ..IndexOptions::default() }, &ASCII_GLYPHS, &mut out, &mut err);
        assert_eq!(status.map_err(|e| e.to_string()), expected.map_err(str::to_owned), "{name}: status");
        assert_eq!(String::from_utf8(out).unwrap(), stdout, "{name}: stdout");
        assert!(err.is_empty(), "{name}: stderr");
    }
}
