use super::kernel_error_entry;
use crate::extract::KernelError;
use crate::shared::{Language, Severity};

#[test]
fn a_defer_is_an_error_with_the_kernels_message_and_the_defer_code() {
    let entry = kernel_error_entry("a.rs", &KernelError::Defer("defer: parse tree contains errors".into()));
    assert_eq!(entry.code.as_deref(), Some("kernel_defer"));
    assert_eq!(entry.severity, Severity::Error);
    assert_eq!(entry.message, "defer: parse tree contains errors");
    assert_eq!(entry.file_path.as_deref(), Some("a.rs"));
}

#[test]
fn an_unsupported_language_is_a_warning_naming_it() {
    let entry = kernel_error_entry("a.vue", &KernelError::Unsupported(Language::Vue));
    assert_eq!(entry.code.as_deref(), Some("unsupported_language"));
    assert_eq!(entry.severity, Severity::Warning);
    assert!(entry.message.contains("vue"), "{}", entry.message);
}

#[test]
fn a_failure_and_a_decode_error_are_errors_with_their_own_codes() {
    let failed = kernel_error_entry("a.go", &KernelError::Failed("no tree".into()));
    assert_eq!(
        (failed.code.as_deref(), failed.severity),
        (Some("parse_error"), Severity::Error)
    );
    assert!(failed.message.contains("no tree"));
    let decode = kernel_error_entry("a.go", &KernelError::Decode("short table".into()));
    assert_eq!(
        (decode.code.as_deref(), decode.severity),
        (Some("kernel_decode"), Severity::Error)
    );
    assert!(decode.message.contains("short table"));
}
