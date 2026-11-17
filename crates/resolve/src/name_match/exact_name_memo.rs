//! `ExactNameMemo`: the files and scans exact-name matching reads, kept for one resolver.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use super::csharp_scope::CsharpMemo;
use super::dart_scope::DartMemo;
use super::exact_name_filters::PythonMemo;
use super::file_text::FileText;

/// What the exact-name candidate filters read, one per resolver beside `RustMemo` (the fork's per-context memos of
/// `name-matcher.ts` at 4fdda779): each file's text and lines, read once per path, and the project's Scala package
/// objects, scanned once, and C#'s and Dart's scope evidence (`csharp`, `dart`), and Python's bare-call
/// evidence (`python`). A file that cannot be read is kept as `None`, so it is not asked for again. `clear` drops
/// everything when the graph or the files change. A memo serves one context.
#[derive(Debug, Default)]
pub struct ExactNameMemo {
    /// Per file: its text and lines (`None` for a file that cannot be read).
    pub(super) files: Mutex<HashMap<String, Option<Arc<FileText>>>>,
    /// Every Scala `package object`, by name, with the simple names it extends (`scala_package_objects`).
    pub(super) package_objects: Mutex<Option<Arc<HashMap<String, Vec<String>>>>>,
    /// C#'s exact-name scope evidence.
    pub(crate) csharp: CsharpMemo,
    /// Dart's scope evidence.
    pub(crate) dart: DartMemo,
    /// Python's bare-call evidence: the module index, built once per memo (until `clear`), and per-file code lines,
    /// imports and bindings.
    pub(crate) python: PythonMemo,
}
