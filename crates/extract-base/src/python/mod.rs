//! Python's walker mappings, hooks and metadata, from languages/python.ts at 4fdda779. The walker runs when the
//! kernel defers a file it cannot parse cleanly.

mod python_body_docstring;
mod python_dedent_docstring;
mod python_extractor;
mod python_hooks;
mod python_import;
mod python_language;
mod python_metadata;
mod python_signature;

pub use python_extractor::PythonExtractor;

#[cfg(test)]
mod parse_python_tests;
#[cfg(test)]
mod python_body_docstring_tests;
#[cfg(test)]
mod python_dedent_docstring_tests;
#[cfg(test)]
mod python_extractor_tests;
#[cfg(test)]
mod python_hooks_tests;
#[cfg(test)]
mod python_import_tests;
#[cfg(test)]
mod python_language_tests;
#[cfg(test)]
mod python_metadata_tests;
#[cfg(test)]
mod python_signature_tests;
