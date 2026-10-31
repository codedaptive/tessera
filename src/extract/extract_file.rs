//! `extract_file`: one source file through the parsing kernel, decoded into the shared data model.

use std::time::Instant;

use super::decode::decode_tables;
use super::{KernelError, KERNEL_LANGUAGES};
use crate::shared::{ExtractionResult, Language};

/// Extract `content` (the text of `file_path`) as `language` with the kernel's walker for that language, then
/// decode its tables. The walk runs under the kernel's stack guard and dispatches exactly as upstream's
/// `extract_file` (`kernel/src/lib.rs`); the decode is the fork's `decodeExtractBuffers`. `duration_ms` is the wall
/// time of the whole call, as the fork's `tryKernelExtract` measures it.
///
/// Errors: a language not in `KERNEL_LANGUAGES` is `Unsupported`; a kernel message containing `defer:` (parse
/// errors, nesting deeper than the stack allows) is `Defer`; any other kernel message is `Failed`; tables that do
/// not decode are `Decode`. The fork's TypeScript-side steps around the kernel call (`preParse` blanking for
/// C/C++/C#, the CommonJS `require` references) are not applied here.
pub fn extract_file(file_path: &str, content: &str, language: Language) -> Result<ExtractionResult, KernelError> {
    if !KERNEL_LANGUAGES.contains(&language) {
        return Err(KernelError::Unsupported(language));
    }
    let started = Instant::now();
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
    result.duration_ms = started.elapsed().as_secs_f64() * 1000.0;
    Ok(result)
}
