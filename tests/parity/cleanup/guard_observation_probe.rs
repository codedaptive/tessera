//! The answer one scripted group probe gives: a fixture-injected errno, the real kernel once, or the real kernel until
//! it reports an absence.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum GuardObservationProbe {
    InjectedError(Option<i32>),
    RealKernel,
    /// The real kernel on each read of the step; a present or unknown answer keeps the step pending.
    RealKernelUntilAbsent,
}
