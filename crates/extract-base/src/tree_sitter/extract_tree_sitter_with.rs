//! Native lifecycle for the grammar-driven walker, stopped by a cancel token. The walker parses UTF-16, as the
//! fork's web-tree-sitter does (S-115), and reads every node position through the layer built for that encoding.
//! The parser and tree release their allocations on return.

use super::{
    parser_error_result, CppBraceState, ExtractorContext, LanguageExtractor, OffsetMap, ParseEncoding, PositionLayer,
};
use crate::commonjs::commonjs_require_refs;
use crate::markup::markup_node;
use crate::{ExtractCancel, KernelError};
use ::shared::ExtractionError;
use ::shared::ExtractionResult;
use ::shared::Language;
use ::shared::NodeKind;
use ::shared::Severity;
use ::tree_sitter::{ParseOptions, ParseState};

/// Extracts `source` with the walker, or `Err(KernelError::Cancelled)` once `cancel` is set: it is checked after
/// pre-parse, by the parser's progress callback, before each node visit, and before each reference flush. Every
/// node it creates carries `updated_at`, and `value_refs` (the `CODEGRAPH_VALUE_REFS` switch) gates same-file value
/// references; the caller supplies both. The walk reads no clock and no environment: `duration_ms` is 0.0, and a
/// caller that wants it timed calls `extract_tree_sitter_timed`. The source is parsed as UTF-16 code units, the
/// fork's input (S-115), so node offsets count two bytes per code unit and the walker reads them through `ctx.layer`.
pub fn extract_tree_sitter_with(
    path: &str,
    source: &str,
    extractor: &dyn LanguageExtractor,
    cancel: &ExtractCancel,
    updated_at: i64,
    value_refs: bool,
) -> Result<ExtractionResult, KernelError> {
    let parsed = extractor.hooks().pre_parse(source, path);
    if cancel.is_set() {
        return Err(KernelError::Cancelled);
    }
    let mut parser = ::tree_sitter::Parser::new();
    if parser.set_language(&extractor.grammar()).is_err() {
        return Ok(parser_error_result(path, extractor.language()));
    }
    let units = parsed.encode_utf16().collect::<Vec<u16>>();
    let mut progress = |_: &ParseState| cancel.is_set();
    // The binding hands the callback a code-unit offset (it halves the C byte offset).
    let mut read = |offset: usize, _| units.get(offset..).unwrap_or(&[]);
    let options = ParseOptions::new().progress_callback(&mut progress);
    let Some(tree) = parser.parse_utf16_le_with_options(&mut read, None, Some(options)) else {
        if cancel.is_set() {
            return Err(KernelError::Cancelled);
        }
        return Ok(failed(path, "Parser returned null tree"));
    };
    let has_error = tree.root_node().has_error();
    let cpp_brace = (extractor.language() == Language::Cpp && has_error)
        .then(|| CppBraceState::scan(&parsed))
        .flatten();
    let layer = PositionLayer::new(OffsetMap::new(&parsed, ParseEncoding::Utf16));
    let mut ctx = ExtractorContext {
        file_path: path,
        source: &parsed,
        source_as_written: source,
        layer: &layer,
        extractor,
        updated_at,
        value_refs,
        result: ExtractionResult::default(),
        node_stack: vec![format!("file:{path}")],
        ids: ::kernel::ids::NodeIdAllocator::default(),
        line_starts: ::kernel::textutil::line_starts(&parsed),
        dependencies: Default::default(),
        hook_frames: Vec::new(),
        namespace_prefix: Vec::new(),
        object_path_owners: Default::default(),
        rust_type_ids: Default::default(),
        re_exports_as_written: None,
        re_export_imports: 0,
        walk_declared_types: matches!(extractor.language(), Language::C | Language::Objc)
            || (extractor.language() == Language::Cpp && (!has_error || cpp_brace.is_some())),
        cpp_brace,
        pascal: Default::default(),
        owns_objects: Default::default(),
        cancel,
    };
    let mut file = markup_node(
        format!("file:{path}"),
        NodeKind::File,
        path.rsplit('/').next().unwrap_or(path),
        path.to_string(),
        path,
        extractor.language(),
        updated_at,
    );
    file.end_line = u32::try_from(parsed.split('\n').count()).unwrap_or(u32::MAX);
    file.is_exported = Some(false);
    file.docstring = extractor
        .hooks()
        .body_docstring(tree.root_node(), &ctx.walk_source())
        .filter(|doc| !doc.is_empty());
    ctx.result.nodes.push(file);
    extractor.hooks().begin_file(tree.root_node(), &mut ctx);
    ctx.extract_file_package(tree.root_node());
    ctx.visit_node(tree.root_node());
    if cancel.is_set() {
        return Err(KernelError::Cancelled);
    }
    ctx.flush_fn_refs(tree.root_node());
    if cancel.is_set() {
        return Err(KernelError::Cancelled);
    }
    ctx.flush_value_refs(tree.root_node());
    if cancel.is_set() {
        return Err(KernelError::Cancelled);
    }
    ctx.flush_pascal_reads();
    ctx.result
        .unresolved_references
        .extend(commonjs_require_refs(path, &parsed, extractor.language()));
    // A re-export's import of its module is not a symbol: a barrel whose other lines failed has lost them.
    let symbols = ctx.result.nodes.len() - 1 - ctx.re_export_imports;
    if has_error && symbols == 0 {
        ctx.result.errors.push(ExtractionError {
            message: format!("{path}: parse produced no symbols (tree has errors) — the file is indexed but contributes nothing to the graph"),
            file_path: None, line: None, column: None,
            severity: Severity::Warning, code: Some("parse_error".into()),
        });
    }
    Ok(ctx.result)
}

fn failed(path: &str, message: &str) -> ExtractionResult {
    ExtractionResult {
        errors: vec![ExtractionError {
            message: format!("Parse error: {message}"),
            file_path: Some(path.to_string()),
            line: None,
            column: None,
            severity: Severity::Error,
            code: Some("parse_error".into()),
        }],
        ..ExtractionResult::default()
    }
}
