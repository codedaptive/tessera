//! Map kernel errors to file outcomes.

use super::FileOutcome;
use crate::extract::KernelError;

pub(super) fn kernel_error_outcome(err: &KernelError) -> FileOutcome {
    match err {
        KernelError::Defer(_) => FileOutcome::Deferred,
        KernelError::Unsupported(_) | KernelError::NotMarkup(_) => FileOutcome::Unsupported,
        KernelError::Failed(_) | KernelError::Decode(_) => FileOutcome::Failed,
    }
}
