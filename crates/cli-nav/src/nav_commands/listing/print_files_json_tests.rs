//! The fork's `files --json` (`codegraph.ts:2008-2012`): `JSON.stringify` of `{path, isTest, language, nodeCount, size,
//! errors}` per file in the given order, each error `{severity, code, message, line}` with the undefined ones left
//! out, two-space indent.

use super::print_files_json;
use ::shared::ExtractionError;
use ::shared::FileRecord;
use ::shared::Language;
use ::shared::Severity;
use ::tool_support::project::test_project::file_record;

fn print(records: &[FileRecord]) -> String {
    let files: Vec<&FileRecord> = records.iter().collect();
    let mut out = Vec::new();
    print_files_json(&files, &mut out).unwrap();
    String::from_utf8(out).unwrap()
}

fn error(severity: Severity, code: Option<&str>, message: &str, line: Option<u32>) -> ExtractionError {
    ExtractionError {
        message: message.into(),
        file_path: Some("b.py".into()),
        line,
        column: Some(3),
        severity,
        code: code.map(String::from),
    }
}

#[test]
fn each_file_is_its_path_is_test_language_count_size_and_errors_in_order() {
    let mut broken = file_record("b.py", Language::Python, 0);
    broken.size = 42;
    broken.errors = Some(vec![
        error(Severity::Error, Some("parse"), "unexpected token", Some(7)),
        error(Severity::Warning, None, "skipped", None),
    ]);
    let records = [file_record("z.ts", Language::Typescript, 2), broken];
    assert_eq!(
        print(&records),
        "[\n  {\n    \"path\": \"z.ts\",\n    \"isTest\": false,\n    \"language\": \"typescript\",\n    \"nodeCount\": 2,\n    \"size\": 100,\n    \"errors\": []\n  },\n  \
         {\n    \"path\": \"b.py\",\n    \"isTest\": false,\n    \"language\": \"python\",\n    \"nodeCount\": 0,\n    \"size\": 42,\n    \"errors\": [\n      \
         {\n        \"severity\": \"error\",\n        \"code\": \"parse\",\n        \"message\": \"unexpected token\",\n        \"line\": 7\n      },\n      \
         {\n        \"severity\": \"warning\",\n        \"message\": \"skipped\"\n      }\n    ]\n  }\n]\n"
    );
}

#[test]
fn golden_test_path_is_marked_as_test() {
    let records = [file_record("packages/kits/QueueKit/python/tests/test_conformance.py", Language::Python, 0)];
    assert_eq!(
        print(&records),
        "[\n  {\n    \"path\": \"packages/kits/QueueKit/python/tests/test_conformance.py\",\n    \"isTest\": true,\n    \"language\": \"python\",\n    \"nodeCount\": 0,\n    \"size\": 100,\n    \"errors\": []\n  }\n]\n"
    );
}
