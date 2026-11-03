//! Diagnostic I/O is best-effort and cannot change or fail the tool answer.
use super::{render_diagnostic_table, DiagnosticSink, ExploreDiagnostics};
use serde_json::Value;
use std::io::Write;
impl ExploreDiagnostics {
    pub(super) fn emit(&self, report: &Value) {
        match &self.sink {
            DiagnosticSink::File(path) => {
                if let Ok(mut file) = std::fs::OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open(path)
                {
                    let _ = writeln!(file, "{report}");
                }
            }
            DiagnosticSink::Json => {
                if let Ok(text) = serde_json::to_string_pretty(report) {
                    let _ = writeln!(std::io::stderr().lock(), "{text}");
                }
            }
            DiagnosticSink::Table => {
                let _ = writeln!(
                    std::io::stderr().lock(),
                    "{}",
                    render_diagnostic_table(report)
                );
            }
        }
    }
}
