//! Map kernel errors to file outcomes.

use super::FileOutcome;
use ::extract_base::KernelError;

pub(super) fn kernel_error_outcome(err: &KernelError) -> FileOutcome {
    match err {
        KernelError::Defer(_) => FileOutcome::Deferred,
        KernelError::Unsupported(_) | KernelError::NotMarkup(_) => FileOutcome::Unsupported,
        KernelError::Failed(_) | KernelError::Decode(_) => FileOutcome::Failed,
        // S-123, S-102 step 1: unreachable until extract's `Cancelled` promotes. Step 3 replaces this arm with an
        // explicit `Cancelled` arm and its tests, and removes the allow.
        #[allow(unreachable_patterns)]
        _ => FileOutcome::Failed,
    }
}
