//! The fallback preserves errors it cannot handle.

use super::walker_fallback::walker_fallback;
use ::extract_base::KernelError;
use ::shared::Language;

#[test]
fn defer_fallback_non_defer_errors_are_returned_unchanged() {
    for error in [KernelError::Failed("grammar failed".into()), KernelError::Decode("bad tables".into()), KernelError::Unsupported(Language::Swift), KernelError::NotMarkup(Language::Swift)] {
        assert_eq!(walker_fallback("a.swift", "class A {}", Language::Swift, error.clone()), Err(error));
    }
}

#[test]
fn defer_fallback_without_an_extractor_returns_the_original_defer() {
    let error = KernelError::Defer("original defer".into());
    assert_eq!(walker_fallback("a.py", "def f(:", Language::Python, error.clone()), Err(error));
}
