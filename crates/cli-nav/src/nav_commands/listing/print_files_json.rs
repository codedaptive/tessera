//! CLI file JSON keeps the fork's field order (path, isTest, language, nodeCount, size, errors) and optional
//! error fields.

use ::shared::FileRecord;
use ::shared::is_test_path;
use ::shared::Severity;
use serde::Serialize;
use std::io::{self, Write};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct FileView<'a> {
    path: &'a str,
    is_test: bool,
    language: &'a str,
    node_count: u32,
    size: u64,
    errors: Vec<ErrorView<'a>>,
}

#[derive(Serialize)]
struct ErrorView<'a> {
    severity: &'a Severity,
    #[serde(skip_serializing_if = "Option::is_none")]
    code: Option<&'a str>,
    message: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    line: Option<u32>,
}

/// Prints the CLI projection as a two-space-indented array, in the store's order.
pub(crate) fn print_files_json(files: &[&FileRecord], out: &mut dyn Write) -> io::Result<()> {
    let records: Vec<FileView<'_>> = files
        .iter()
        .map(|file| FileView {
            path: &file.path,
            is_test: is_test_path(&file.path),
            language: file.language.as_str(),
            node_count: file.node_count,
            size: file.size,
            errors: file
                .errors
                .iter()
                .flatten()
                .map(|error| ErrorView {
                    severity: &error.severity,
                    code: error.code.as_deref(),
                    message: &error.message,
                    line: error.line,
                })
                .collect(),
        })
        .collect();
    serde_json::to_writer_pretty(&mut *out, &records).map_err(io::Error::other)?;
    writeln!(out)
}
