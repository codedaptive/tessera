use super::orphans_answer::orphans_answer;
use std::path::PathBuf;
use store::StoreError;

#[test]
fn zut_ok_text_passes_through_byte_for_byte() {
    let text = "first line\n✗ second line\n\0";
    assert_eq!(orphans_answer(Ok(text.into())).as_bytes(), text.as_bytes());
}

#[test]
fn zut_store_error_is_prefixed_with_cross() {
    let error = StoreError::NoIndex { path: PathBuf::from("/x") };
    assert_eq!(orphans_answer(Err(error)), "✗ no index at /x");
}
