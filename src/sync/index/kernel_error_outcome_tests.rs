use super::kernel_error_outcome::kernel_error_outcome;
use super::FileOutcome;
use crate::extract::KernelError;
use crate::shared::Language;

#[test]
fn every_kernel_error_maps_to_its_file_outcome() {
    for (error, outcome) in [
        (KernelError::Defer("defer".into()), FileOutcome::Deferred),
        (
            KernelError::Unsupported(Language::Rust),
            FileOutcome::Unsupported,
        ),
        (
            KernelError::NotMarkup(Language::Rust),
            FileOutcome::Unsupported,
        ),
        (KernelError::Failed("failed".into()), FileOutcome::Failed),
        (KernelError::Decode("decode".into()), FileOutcome::Failed),
    ] {
        assert_eq!(kernel_error_outcome(&error), outcome);
    }
}
