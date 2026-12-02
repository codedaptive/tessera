//! `ConnectState`: how far a listener's pipe instance has got.

/// Where the wait for a client on one instance stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ConnectState {
    /// No connect begun yet (or the last one failed).
    Idle,
    /// `ConnectNamedPipe` is pending: the kernel owns `overlapped` until it completes or is cancelled.
    InFlight,
    /// A client is connected; the instance is ready to accept.
    Connected,
}
