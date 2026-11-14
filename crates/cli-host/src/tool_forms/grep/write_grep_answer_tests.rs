mod integration {
    use super::super::write_grep_answer::write_grep_answer;
    use tool_grep::grep::result::{GrepGroup, GrepHit, GrepResult};
    use tool_support::text_search::{GrepError, GrepTruncated};

    fn write(answer: Result<GrepResult, GrepError>, json: bool) -> (i32, String, String) {
        let mut out = Vec::new();
        let mut err = Vec::new();
        let code = write_grep_answer(answer, "needle", json, &mut out, &mut err);
        (code, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
    }

    fn empty() -> GrepResult {
        GrepResult { pattern: "needle".into(), files_searched: 1, total_hits: 0, groups: vec![], truncated: GrepTruncated { files: 0, hits: 0 }, saved: None, strict: false }
    }

    #[test]
    fn pattern_error_includes_pattern() {
        assert_eq!(write(Err(GrepError::Pattern("bad syntax".into())), false), (1, "".into(), "✗ invalid pattern \"needle\": bad syntax\n".into()));
    }

    #[test]
    fn scope_error_is_printed_directly() {
        assert_eq!(write(Err(GrepError::Scope("bad scope".into())), false), (1, "".into(), "✗ bad scope\n".into()));
    }

    #[test]
    fn missing_rg_error_is_printed_directly() {
        assert_eq!(write(Err(GrepError::RgMissing("rg missing".into())), false), (1, "".into(), "✗ rg missing\n".into()));
    }

    #[test]
    fn failed_search_gets_grep_failed_prefix() {
        assert_eq!(write(Err(GrepError::Failed("oops".into())), false), (1, "".into(), "✗ grep failed: oops\n".into()));
    }

    #[test]
    fn zero_hits_prints_note_on_stderr() {
        assert_eq!(write(Ok(empty()), false), (0, "".into(), "no hits for \"needle\" in 1 indexed files. The pattern may be too specific — retry with a bare symbol name or short substring (drop the receiver, full signature, and regex anchors). All indexed code was searched; use a raw grep only for unindexed files (docs, configs, brand-new files)\n".into()));
    }

    #[test]
    fn json_zero_hits_prints_json_to_stdout() {
        assert_eq!(write(Ok(empty()), true), (0, "{\n  \"pattern\": \"needle\",\n  \"filesSearched\": 1,\n  \"totalHits\": 0,\n  \"groups\": [],\n  \"truncated\": {\n    \"files\": 0,\n    \"hits\": 0\n  }\n}\n".into(), "".into()));
    }

    #[test]
    fn hits_print_formatted_text_to_stdout() {
        let mut result = empty();
        result.total_hits = 1;
        result.groups.push(GrepGroup { symbol: None, path: "src/a.ts".into(), in_degree: 0, hits: vec![GrepHit { line: 3, text: "needle".into(), cut_surrogate: None }], questionable_in_degree: None, stale: false });
        assert_eq!(write(Ok(result), false), (0, "\"needle\" — 1 hits in 1 symbols across 1 files (searched 1 indexed files)\n\nsrc/a.ts (module level) · 0 in-edges\n  L3: needle\n".into(), "".into()));
    }
}
