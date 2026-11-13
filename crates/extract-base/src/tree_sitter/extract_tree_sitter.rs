//! Native lifecycle for the grammar-driven walker. The parser and tree release their allocations on return.

use super::{parser_error_result, CppBraceState, ExtractorContext, LanguageExtractor};
use crate::commonjs::commonjs_require_refs;
use crate::markup::markup_node;
use crate::markup::now_ms;
use ::shared::ExtractionError;
use ::shared::ExtractionResult;
use ::shared::Language;
use ::shared::NodeKind;
use ::shared::Severity;
use std::time::Instant;

pub fn extract_tree_sitter(
    path: &str,
    source: &str,
    extractor: &dyn LanguageExtractor,
) -> ExtractionResult {
    let start = Instant::now();
    let parsed = extractor.hooks().pre_parse(source, path);
    let mut parser = ::tree_sitter::Parser::new();
    if parser.set_language(&extractor.grammar()).is_err() {
        return parser_error_result(path, extractor.language(), start);
    }
    let Some(tree) = parser.parse(parsed.as_ref(), None) else {
        return failed(path, "Parser returned null tree", start);
    };
    let has_error = tree.root_node().has_error();
    let cpp_brace = (extractor.language() == Language::Cpp && has_error)
        .then(|| CppBraceState::scan(&parsed))
        .flatten();
    let mut ctx = ExtractorContext {
        file_path: path,
        source: &parsed,
        source_as_written: source,
        extractor,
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
        walk_declared_types: extractor.language() == Language::C
            || (extractor.language() == Language::Cpp && (!has_error || cpp_brace.is_some())),
        cpp_brace,
        pascal: Default::default(),
        owns_objects: Default::default(),
    };
    let mut file = markup_node(
        format!("file:{path}"),
        NodeKind::File,
        path.rsplit('/').next().unwrap_or(path),
        path.to_string(),
        path,
        extractor.language(),
        now_ms(),
    );
    file.end_line = u32::try_from(parsed.split('\n').count()).unwrap_or(u32::MAX);
    file.is_exported = Some(false);
    file.docstring = extractor
        .hooks()
        .body_docstring(tree.root_node(), &parsed)
        .filter(|doc| !doc.is_empty());
    ctx.result.nodes.push(file);
    extractor.hooks().begin_file(tree.root_node(), &mut ctx);
    ctx.extract_file_package(tree.root_node());
    ctx.visit_node(tree.root_node());
    ctx.flush_fn_refs(tree.root_node());
    ctx.flush_value_refs(tree.root_node());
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
    ctx.result.duration_ms = start.elapsed().as_secs_f64() * 1000.0;
    ctx.result
}

fn failed(path: &str, message: &str, start: Instant) -> ExtractionResult {
    ExtractionResult {
        errors: vec![ExtractionError {
            message: format!("Parse error: {message}"),
            file_path: Some(path.to_string()),
            line: None,
            column: None,
            severity: Severity::Error,
            code: Some("parse_error".into()),
        }],
        duration_ms: start.elapsed().as_secs_f64() * 1000.0,
        ..ExtractionResult::default()
    }
}
