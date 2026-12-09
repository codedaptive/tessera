//! `OwnerOnlyDescriptor`: a security descriptor that the user this process runs as owns and whose DACL allows
//! only that user.

use windows_sys::Win32::Security::SECURITY_ATTRIBUTES;

/// Security attributes, not inheritable, whose descriptor makes the current user (by the process token's user
/// SID) the owner and gives that user full control. That SID is the only one with an ACE; as owner, the user
/// also has the owner's implicit READ_CONTROL and WRITE_DAC. The descriptor is freed on drop.
pub(super) struct OwnerOnlyDescriptor {
    pub(super) attributes: SECURITY_ATTRIBUTES,
}
