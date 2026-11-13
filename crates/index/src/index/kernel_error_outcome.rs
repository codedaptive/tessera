//! Map kernel errors to file outcomes.

use super::FileOutcome;
use ::extract_base::KernelError;

pub(super) fn kernel_error_outcome(err: &KernelError) -> FileOutcome {
    match err {
        KernelError::Defer(_) => FileOutcome::Deferred,
        KernelError::Unsupported(_) | KernelError::NotMarkup(_) => FileOutcome::Unsupported,
        // S-123: a cancelled extraction is a failed file, as the fork records a cancelled parse as `parse_error`.
        KernelError::Failed(_) | KernelError::Decode(_) | KernelError::Cancelled => FileOutcome::Failed,
    }
}
