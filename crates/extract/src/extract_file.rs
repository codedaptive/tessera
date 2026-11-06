//! `extract_file`: one source file through the parsing kernel, decoded into the shared data model.

use std::time::Instant;

use super::commonjs::commonjs_require_refs;
use super::cppmacro::append_cpp_macro_methods;
use super::decode::decode_tables;
use super::preparse::pre_parse;
use super::{KernelError, KERNEL_LANGUAGES};
use crate::shared::{ExtractionResult, Language};

/// Extract `content` (the text of `file_path`) as `language` with the kernel's walker for that language, then
/// decode its tables, with some of the fork's TypeScript-side steps around the kernel call: the offset-preserving
/// `preParse` first (`pre_parse`: C, C++ and C# blanking), so for those languages the kernel parses the bytes it
/// parses in the fork, and after the decode what is read from the source as written: a CommonJS `require`
/// reference, and for C++ the methods the file's own macros define (`append_cpp_macro_methods`, which the fork runs
/// after `tryKernelExtract` returns). Not applied: the fork's `preParse` hooks for TypeScript/TSX, Kotlin and Swift,
/// and its restore of TypeScript re-export signatures from the source as written. The walk runs under the kernel's
/// stack guard and dispatches exactly as upstream's `extract_file` (`kernel/src/lib.rs`); the decode is the fork's
/// `decodeExtractBuffers`. `duration_ms` is the wall time up to the CommonJS references, as the fork's
/// `tryKernelExtract` measures it (the macro methods come after).
///
/// Errors: a language not in `KERNEL_LANGUAGES` is `Unsupported`; a kernel message containing `defer:` (parse
/// errors, nesting deeper than the stack allows) is `Defer`; any other kernel message is `Failed`; tables that do
/// not decode are `Decode`.
pub fn extract_file(file_path: &str, content: &str, language: Language) -> Result<ExtractionResult, KernelError> {
    if !KERNEL_LANGUAGES.contains(&language) {
        return Err(KernelError::Unsupported(language));
    }
    let started = Instant::now();
    let source = content;
    let pre = pre_parse(file_path, source, language);
    let content: &str = &pre;
    let lang = language.as_str();
    let out = crate::stack::run_guarded(|| match lang {
        "java" => crate::java::extract(file_path, content),
        "python" => crate::python::extract(file_path, content),
        "go" => crate::go::extract(file_path, content),
        "c" | "cpp" => crate::ccpp::extract(file_path, content, lang),
        "rust" => crate::rustlang::extract(file_path, content),
        "csharp" => crate::csharp::extract(file_path, content),
        "ruby" => crate::ruby::extract(file_path, content),
        "php" => crate::php::extract(file_path, content),
        "swift" => crate::swift::extract(file_path, content),
        "kotlin" => crate::kotlin::extract(file_path, content),
        "r" => crate::rlang::extract(file_path, content),
        "lua" | "luau" => crate::lua::extract(file_path, content, lang),
        "scala" => crate::scala::extract(file_path, content),
        "dart" => crate::dart::extract(file_path, content),
        _ => crate::tsjs::extract(file_path, content, lang),
    })
    .map_err(|message| {
        if message.contains("defer:") {
            KernelError::Defer(message)
        } else {
            KernelError::Failed(message)
        }
    })?;
    let mut result = decode_tables(&out, file_path, language)?;
    result.unresolved_references.extend(commonjs_require_refs(file_path, source, language));
    result.duration_ms = started.elapsed().as_secs_f64() * 1000.0;
    if language == Language::Cpp {
        append_cpp_macro_methods(&mut result, file_path, source, content);
    }
    Ok(result)
}
